//! Rows as SQLAlchemy gave them to views and templates: `Rec` keeps each column with the Python
//! type it had (str, int, float, bool, naive or aware datetime), so templates see the same
//! values (`log.created_at.isoformat()`) and views can port attribute access one to one.

use std::sync::Arc;

use chrono::{DateTime, NaiveDateTime, Utc};
use indexmap::IndexMap;
use minijinja::value::{Enumerator, Object, ObjectRepr, Value};
use serde_json::Value as Json;
use sqlx::postgres::{PgArguments, PgRow};
use sqlx::{Column, PgExecutor, Row, TypeInfo};

use crate::templates::{PyDateTime, isoformat};

#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    Null,
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Ts(NaiveDateTime),
    Tstz(DateTime<Utc>),
}

impl Cell {
    pub fn to_value(&self) -> Value {
        match self {
            Cell::Null => Value::from(()),
            Cell::Str(s) => Value::from(s.clone()),
            Cell::Int(i) => Value::from(*i),
            Cell::Float(f) => Value::from(*f),
            Cell::Bool(b) => Value::from(*b),
            Cell::Ts(t) => PyDateTime::naive(*t),
            Cell::Tstz(t) => PyDateTime::utc(*t),
        }
    }

    /// The value as Python's json module would see it (datetimes need explicit formatting).
    pub fn to_json(&self) -> Json {
        match self {
            Cell::Null => Json::Null,
            Cell::Str(s) => Json::String(s.clone()),
            Cell::Int(i) => Json::from(*i),
            Cell::Float(f) => crate::user_sessions::float_json(*f),
            Cell::Bool(b) => Json::Bool(*b),
            Cell::Ts(t) => Json::String(isoformat(t, false, 'T')),
            Cell::Tstz(t) => Json::String(isoformat(&t.naive_utc(), true, 'T')),
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Cell::Null)
    }

    /// Python truthiness.
    pub fn truthy(&self) -> bool {
        match self {
            Cell::Null => false,
            Cell::Str(s) => !s.is_empty(),
            Cell::Int(i) => *i != 0,
            Cell::Float(f) => *f != 0.0,
            Cell::Bool(b) => *b,
            Cell::Ts(_) | Cell::Tstz(_) => true,
        }
    }

    /// The instant in UTC for either datetime kind (naive columns hold UTC).
    pub fn utc(&self) -> Option<DateTime<Utc>> {
        match self {
            Cell::Ts(t) => Some(t.and_utc()),
            Cell::Tstz(t) => Some(*t),
            _ => None,
        }
    }
}

/// One row: column name to cell, in column order, plus computed attributes views add.
#[derive(Debug, Clone, Default)]
pub struct Rec(pub IndexMap<String, Cell>);

static NULL: Cell = Cell::Null;

impl Rec {
    pub fn get(&self, k: &str) -> &Cell {
        self.0.get(k).unwrap_or(&NULL)
    }
    pub fn s(&self, k: &str) -> Option<&str> {
        match self.get(k) {
            Cell::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn str_or(&self, k: &str, d: &str) -> String {
        self.s(k).unwrap_or(d).to_string()
    }
    pub fn i(&self, k: &str) -> Option<i64> {
        match self.get(k) {
            Cell::Int(i) => Some(*i),
            Cell::Float(f) => Some(*f as i64),
            _ => None,
        }
    }
    pub fn f(&self, k: &str) -> Option<f64> {
        match self.get(k) {
            Cell::Float(f) => Some(*f),
            Cell::Int(i) => Some(*i as f64),
            _ => None,
        }
    }
    pub fn b(&self, k: &str) -> bool {
        self.get(k).truthy()
    }
    pub fn opt_b(&self, k: &str) -> Option<bool> {
        match self.get(k) {
            Cell::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn ts(&self, k: &str) -> Option<DateTime<Utc>> {
        self.get(k).utc()
    }
    pub fn set(&mut self, k: &str, c: Cell) {
        self.0.insert(k.to_string(), c);
    }
    pub fn id(&self) -> String {
        match self.get("id") {
            Cell::Str(s) => s.clone(),
            Cell::Int(i) => i.to_string(),
            _ => String::new(),
        }
    }
    /// The row for templates: attribute access like the SQLAlchemy object.
    pub fn value(&self) -> Value {
        Value::from_object(RecObject(Arc::new(self.clone()), IndexMap::new()))
    }
    /// The row plus extra attributes (relationships, properties) for templates.
    pub fn value_with(&self, extra: Vec<(&str, Value)>) -> Value {
        Value::from_object(RecObject(
            Arc::new(self.clone()),
            extra.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
        ))
    }
}

#[derive(Debug)]
struct RecObject(Arc<Rec>, IndexMap<String, Value>);

impl Object for RecObject {
    fn repr(self: &Arc<Self>) -> ObjectRepr {
        ObjectRepr::Map
    }
    fn get_value(self: &Arc<Self>, key: &Value) -> Option<Value> {
        let k = key.as_str()?;
        if let Some(v) = self.1.get(k) {
            return Some(v.clone());
        }
        self.0.0.get(k).map(Cell::to_value)
    }
    fn enumerate(self: &Arc<Self>) -> Enumerator {
        let keys: Vec<Value> = self
            .0
            .0
            .keys()
            .chain(self.1.keys())
            .map(|k| Value::from(k.clone()))
            .collect();
        Enumerator::Values(keys)
    }
}

pub fn cell_from(row: &PgRow, idx: usize) -> Cell {
    let col = &row.columns()[idx];
    let ty = col.type_info().name().to_ascii_uppercase();
    macro_rules! get {
        ($t:ty) => {
            row.try_get::<Option<$t>, _>(idx).ok().flatten()
        };
    }
    match ty.as_str() {
        "BOOL" => get!(bool).map_or(Cell::Null, Cell::Bool),
        "INT2" => get!(i16).map_or(Cell::Null, |v| Cell::Int(v.into())),
        "INT4" => get!(i32).map_or(Cell::Null, |v| Cell::Int(v.into())),
        "INT8" => get!(i64).map_or(Cell::Null, Cell::Int),
        "FLOAT4" => get!(f32).map_or(Cell::Null, |v| Cell::Float(v.into())),
        "FLOAT8" | "NUMERIC" => get!(f64).map_or(Cell::Null, Cell::Float),
        "TIMESTAMP" => get!(NaiveDateTime).map_or(Cell::Null, Cell::Ts),
        "TIMESTAMPTZ" => get!(DateTime<Utc>).map_or(Cell::Null, Cell::Tstz),
        "JSON" | "JSONB" => get!(Json).map_or(Cell::Null, |v| {
            Cell::Str(crate::pyjson::dumps(&v, crate::pyjson::DUMPS))
        }),
        "DATE" => get!(chrono::NaiveDate).map_or(Cell::Null, |d| Cell::Str(d.to_string())),
        _ => get!(String).map_or(Cell::Null, Cell::Str),
    }
}

pub fn rec(row: &PgRow) -> Rec {
    let mut m = IndexMap::new();
    for (i, c) in row.columns().iter().enumerate() {
        m.insert(c.name().to_string(), cell_from(row, i));
    }
    Rec(m)
}

pub type Query<'q> = sqlx::query::Query<'q, sqlx::Postgres, PgArguments>;

pub async fn all(db: impl PgExecutor<'_>, q: Query<'_>) -> sqlx::Result<Vec<Rec>> {
    Ok(q.fetch_all(db).await?.iter().map(rec).collect())
}

pub async fn one(db: impl PgExecutor<'_>, q: Query<'_>) -> sqlx::Result<Option<Rec>> {
    Ok(q.fetch_optional(db).await?.as_ref().map(rec))
}

pub fn values(recs: &[Rec]) -> Value {
    Value::from(recs.iter().map(Rec::value).collect::<Vec<_>>())
}
