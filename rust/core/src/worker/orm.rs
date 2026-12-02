//! A small unit of work with SQLAlchemy session semantics, so ported task code keeps the
//! original's commit points: objects carry dirty columns until `commit` writes every pending
//! insert, update and delete of the session (as `db.session.commit()` flushes everything),
//! `rollback` drops pending work and reloads persistent objects, and values read after a commit
//! are what the database returns (expire_on_commit: aware datetimes come back naive).

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use chrono::Utc;
use indexmap::IndexMap;
use sqlx::PgPool;

use crate::db::{self, Cell};

/// Handle of an object in its session.
pub type H = usize;

struct Obj {
    table: &'static str,
    vals: IndexMap<String, Cell>,
    dirty: Vec<String>,
    new: bool,
    deleted: bool,
}

pub struct Session {
    pub db: PgPool,
    objs: Vec<Obj>,
}

static TYPES: LazyLock<Mutex<HashMap<String, HashMap<String, String>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

async fn column_types(db: &PgPool, table: &str) -> sqlx::Result<HashMap<String, String>> {
    if let Some(t) = TYPES.lock().expect("types").get(table) {
        return Ok(t.clone());
    }
    let rows: Vec<(String, String)> = sqlx::query_as("SELECT column_name::text, udt_name::text FROM information_schema.columns WHERE table_schema = 'public' AND table_name = $1")
        .bind(table)
        .fetch_all(db)
        .await?;
    let m: HashMap<String, String> = rows.into_iter().collect();
    TYPES
        .lock()
        .expect("types")
        .insert(table.to_string(), m.clone());
    Ok(m)
}

fn bind<'q>(q: db::Query<'q>, c: &Cell, udt: &str) -> db::Query<'q> {
    let ts = |c: &Cell| c.utc();
    match udt {
        "int4" | "int2" => q.bind(match c {
            Cell::Int(i) => Some(*i as i32),
            Cell::Float(f) => Some(*f as i32),
            Cell::Bool(b) => Some(i32::from(*b)),
            _ => None,
        }),
        "int8" => q.bind(match c {
            Cell::Int(i) => Some(*i),
            _ => None,
        }),
        "float8" | "float4" | "numeric" => q.bind(match c {
            Cell::Float(f) => Some(*f),
            Cell::Int(i) => Some(*i as f64),
            _ => None,
        }),
        "bool" => q.bind(match c {
            Cell::Bool(b) => Some(*b),
            _ => None,
        }),
        "timestamp" => q.bind(ts(c).map(|t| t.naive_utc())),
        "timestamptz" => q.bind(ts(c)),
        _ => q.bind(match c {
            Cell::Null => None,
            Cell::Str(s) => Some(s.clone()),
            Cell::Int(i) => Some(i.to_string()),
            other => Some(format!("{other:?}")),
        }),
    }
}

/// `datetime.now(timezone.utc)` (aware until the session reloads it).
pub fn now() -> Cell {
    Cell::Tstz(Utc::now())
}

pub fn s(v: &str) -> Cell {
    Cell::Str(v.to_string())
}

pub fn opt_s(v: Option<&str>) -> Cell {
    v.map_or(Cell::Null, s)
}

pub fn opt_i(v: Option<i64>) -> Cell {
    v.map_or(Cell::Null, Cell::Int)
}

impl Session {
    pub fn new(db: &PgPool) -> Session {
        Session {
            db: db.clone(),
            objs: Vec::new(),
        }
    }

    /// Load one row (`Model.query.filter(...).first()`) into the session; an object already in
    /// the session (same table and id) is returned as is, as the identity map does.
    pub async fn load(&mut self, table: &'static str, q: db::Query<'_>) -> sqlx::Result<Option<H>> {
        let Some(rec) = db::one(&self.db, q).await? else {
            return Ok(None);
        };
        let id = rec.id();
        if let Some(h) = self
            .objs
            .iter()
            .position(|o| o.table == table && !o.deleted && id_of(&o.vals) == id)
        {
            return Ok(Some(h));
        }
        self.objs.push(Obj {
            table,
            vals: rec.0,
            dirty: Vec::new(),
            new: false,
            deleted: false,
        });
        Ok(Some(self.objs.len() - 1))
    }

    /// `populate_existing`: reload the row even if the object is in the session.
    pub async fn load_fresh(&mut self, table: &'static str, id: &str) -> sqlx::Result<Option<H>> {
        let sql = format!("SELECT * FROM \"{table}\" WHERE id = $1");
        let Some(rec) = db::one(
            &self.db,
            sqlx::query(sqlx::AssertSqlSafe(sql.as_str())).bind(id.to_string()),
        )
        .await?
        else {
            return Ok(None);
        };
        if let Some(h) = self
            .objs
            .iter()
            .position(|o| o.table == table && !o.deleted && id_of(&o.vals) == id)
        {
            self.objs[h].vals = rec.0;
            self.objs[h].dirty.clear();
            return Ok(Some(h));
        }
        self.objs.push(Obj {
            table,
            vals: rec.0,
            dirty: Vec::new(),
            new: false,
            deleted: false,
        });
        Ok(Some(self.objs.len() - 1))
    }

    /// Reload an expired object (its next attribute access in SQLAlchemy).
    pub async fn refresh(&mut self, h: H) -> sqlx::Result<()> {
        let o = &self.objs[h];
        if o.deleted || o.new || !o.dirty.is_empty() {
            return Ok(());
        }
        let sql = format!("SELECT * FROM \"{}\" WHERE id = $1", o.table);
        match db::one(
            &self.db,
            sqlx::query(sqlx::AssertSqlSafe(sql.as_str())).bind(id_of(&o.vals)),
        )
        .await?
        {
            Some(rec) => self.objs[h].vals = rec.0,
            None => self.objs[h].deleted = true,
        }
        Ok(())
    }

    pub async fn get_by_id(&mut self, table: &'static str, id: &str) -> sqlx::Result<Option<H>> {
        if let Some(h) = self
            .objs
            .iter()
            .position(|o| o.table == table && !o.deleted && id_of(&o.vals) == id)
        {
            return Ok(Some(h));
        }
        let sql = format!("SELECT * FROM \"{table}\" WHERE id = $1");
        self.load(
            table,
            sqlx::query(sqlx::AssertSqlSafe(sql.as_str())).bind(id.to_string()),
        )
        .await
    }

    /// `db.session.add(Model(...))` with the column values the model's defaults produce.
    pub fn add(&mut self, table: &'static str, vals: Vec<(&str, Cell)>) -> H {
        let vals: IndexMap<String, Cell> =
            vals.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        self.objs.push(Obj {
            table,
            vals,
            dirty: Vec::new(),
            new: true,
            deleted: false,
        });
        self.objs.len() - 1
    }

    pub fn delete(&mut self, h: H) {
        self.objs[h].deleted = true;
    }

    pub fn get(&self, h: H, col: &str) -> &Cell {
        static NULL: Cell = Cell::Null;
        self.objs[h].vals.get(col).unwrap_or(&NULL)
    }
    pub fn str(&self, h: H, col: &str) -> Option<String> {
        match self.get(h, col) {
            Cell::Str(s) => Some(s.clone()),
            _ => None,
        }
    }
    pub fn int(&self, h: H, col: &str) -> Option<i64> {
        match self.get(h, col) {
            Cell::Int(i) => Some(*i),
            _ => None,
        }
    }
    pub fn bool(&self, h: H, col: &str) -> bool {
        self.get(h, col).truthy()
    }
    pub fn id(&self, h: H) -> String {
        id_of(&self.objs[h].vals)
    }

    pub fn set(&mut self, h: H, col: &str, v: Cell) {
        let o = &mut self.objs[h];
        o.vals.insert(col.to_string(), v);
        if !o.dirty.iter().any(|d| d == col) {
            o.dirty.push(col.to_string());
        }
    }

    /// Flush every pending change in one transaction, then expire (reload) persistent objects.
    pub async fn commit(&mut self) -> sqlx::Result<()> {
        let mut tx = self.db.begin().await?;
        for o in self.objs.iter() {
            let types = column_types(&self.db, o.table).await?;
            let udt = |c: &str| types.get(c).cloned().unwrap_or_default();
            if o.deleted {
                if !o.new {
                    let sql = format!("DELETE FROM \"{}\" WHERE id = $1", o.table);
                    sqlx::query(sqlx::AssertSqlSafe(sql.as_str()))
                        .bind(id_of(&o.vals))
                        .execute(&mut *tx)
                        .await?;
                }
            } else if o.new {
                let cols: Vec<&String> = o.vals.keys().collect();
                let sql = format!(
                    "INSERT INTO \"{}\" ({}) VALUES ({})",
                    o.table,
                    cols.iter()
                        .map(|c| format!("\"{c}\""))
                        .collect::<Vec<_>>()
                        .join(", "),
                    (1..=cols.len())
                        .map(|i| format!("${i}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                let mut q = sqlx::query(sqlx::AssertSqlSafe(sql.as_str()));
                for c in &cols {
                    q = bind(q, &o.vals[*c], &udt(c));
                }
                q.execute(&mut *tx).await?;
            } else if !o.dirty.is_empty() {
                let sets: Vec<String> = o
                    .dirty
                    .iter()
                    .enumerate()
                    .map(|(i, c)| format!("\"{c}\" = ${}", i + 1))
                    .collect();
                let sql = format!(
                    "UPDATE \"{}\" SET {} WHERE id = ${}",
                    o.table,
                    sets.join(", "),
                    o.dirty.len() + 1
                );
                let mut q = sqlx::query(sqlx::AssertSqlSafe(sql.as_str()));
                for c in &o.dirty {
                    q = bind(q, o.vals.get(c).unwrap_or(&Cell::Null), &udt(c));
                }
                q.bind(id_of(&o.vals)).execute(&mut *tx).await?;
            }
        }
        tx.commit().await?;
        for o in self.objs.iter_mut() {
            o.new = false;
            o.dirty.clear();
        }
        self.expire().await
    }

    /// Drop pending inserts and unflushed changes; persistent objects are reloaded.
    pub async fn rollback(&mut self) -> sqlx::Result<()> {
        for o in self.objs.iter_mut() {
            if o.new {
                // Transient again: never written, never reloaded.
                o.deleted = true;
                o.new = false;
            } else {
                o.deleted = false;
            }
            o.dirty.clear();
        }
        self.expire().await
    }

    async fn expire(&mut self) -> sqlx::Result<()> {
        for o in self.objs.iter_mut() {
            if o.deleted {
                continue;
            }
            let sql = format!("SELECT * FROM \"{}\" WHERE id = $1", o.table);
            match db::one(
                &self.db,
                sqlx::query(sqlx::AssertSqlSafe(sql.as_str())).bind(id_of(&o.vals)),
            )
            .await?
            {
                Some(rec) => o.vals = rec.0,
                None => o.deleted = true,
            }
        }
        // Deleted and transient objects never come back.
        Ok(())
    }
}

fn id_of(vals: &IndexMap<String, Cell>) -> String {
    match vals.get("id") {
        Some(Cell::Str(s)) => s.clone(),
        Some(Cell::Int(i)) => i.to_string(),
        _ => String::new(),
    }
}

/// Python `str(datetime)` of a cell (naive: no offset; aware: `+00:00`).
pub fn py_dt_str(c: &Cell) -> String {
    match c {
        Cell::Ts(t) => crate::templates::isoformat(t, false, ' '),
        Cell::Tstz(t) => crate::templates::isoformat(&t.naive_utc(), true, ' '),
        Cell::Null => "None".into(),
        other => format!("{other:?}"),
    }
}

/// `dt.isoformat()` of a cell.
pub fn py_isoformat(c: &Cell) -> Option<String> {
    match c {
        Cell::Ts(t) => Some(crate::templates::isoformat(t, false, 'T')),
        Cell::Tstz(t) => Some(crate::templates::isoformat(&t.naive_utc(), true, 'T')),
        _ => None,
    }
}
