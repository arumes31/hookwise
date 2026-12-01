//! Written by `rust-anything app lift`: every route is answered in Rust.

use std::collections::HashMap;

use axum::Router;
use axum::extract::Request;
use axum::response::Response;
use axum::routing::any;

mod hookwise_core;

/// The parameters of `route` (`/users/{id}`, `/files/{*rest}`) in `path`, percent-decoded; one
/// whose escapes are not UTF-8 stays as sent.
fn path_params(route: &str, path: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let mut segments = path.trim_start_matches('/').split('/');
    for part in route.trim_start_matches('/').split('/') {
        if let Some(name) = part.strip_prefix("{*").and_then(|p| p.strip_suffix('}')) {
            let rest: Vec<&str> = segments.by_ref().collect();
            out.insert(name.to_string(), decode(&rest.join("/")));
            break;
        }
        let segment = segments.next().unwrap_or_default();
        if let Some(name) = part.strip_prefix('{').and_then(|p| p.strip_suffix('}')) {
            out.insert(name.to_string(), decode(segment));
        }
    }
    out
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = |at: usize| bytes.get(at).and_then(|b| char::from(*b).to_digit(16));
        if bytes[i] == b'%'
            && let (Some(high), Some(low)) = (hex(i + 1), hex(i + 2))
        {
            out.push((high * 16 + low) as u8);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| text.to_string())
}

pub fn router() -> Router {
    Router::new()
        .route("/", any(route_1))
        .route("/admin/backup", any(route_2))
        .route("/admin/clear-cache", any(route_3))
        .route("/admin/generate-api-key", any(route_4))
        .route("/admin/llm-test", any(route_5))
        .route("/admin/llm-test/status/{task_id}", any(route_6))
        .route("/admin/maintenance", any(route_7))
        .route("/admin/restore", any(route_8))
        .route("/api/activity/events/{log_id}/annotation", any(route_9))
        .route("/api/activity/history", any(route_10))
        .route("/api/activity/stream", any(route_11))
        .route("/api/activity/trigger-timeout-check", any(route_12))
        .route("/api/cw/boards", any(route_13))
        .route("/api/cw/companies", any(route_14))
        .route("/api/cw/items/{board_id}", any(route_15))
        .route("/api/cw/priorities", any(route_16))
        .route("/api/cw/statuses/{board_id}", any(route_17))
        .route("/api/cw/subtypes/{board_id}", any(route_18))
        .route("/api/cw/types/{board_id}", any(route_19))
        .route("/api/dashboard/analytics", any(route_20))
        .route("/api/dashboard/overview", any(route_21))
        .route("/api/dashboard/preferences", any(route_22))
        .route("/api/debug/process", any(route_23))
        .route("/api/endpoints/summary", any(route_24))
        .route("/api/entra/settings", any(route_25))
        .route("/api/feedback", any(route_26))
        .route("/api/health/llm", any(route_27))
        .route("/api/history/advanced", any(route_28))
        .route("/api/history/dlq/replay", any(route_29))
        .route("/api/history/operations", any(route_30))
        .route("/api/history/saved-searches", any(route_31))
        .route("/api/history/saved-searches/{search_id}", any(route_32))
        .route("/api/history/{log_id}/diagnostics", any(route_33))
        .route("/api/history/{log_id}/replay-edits", any(route_34))
        .route("/api/history/{log_id}/retry", any(route_35))
        .route("/api/logs/{log_id}/replay", any(route_36))
        .route("/api/permissions", any(route_37))
        .route("/api/roles", any(route_38))
        .route("/api/roles/{role_id}", any(route_39))
        .route("/api/stats", any(route_40))
        .route("/api/stats/history", any(route_41))
        .route("/api/users", any(route_42))
        .route("/api/users/{user_id}", any(route_43))
        .route("/api/users/{user_id}/authorization-override", any(route_44))
        .route("/api/users/{user_id}/entra-binding", any(route_45))
        .route("/api/users/{user_id}/mfa", any(route_46))
        .route("/api/users/{user_id}/password", any(route_47))
        .route("/api/users/{user_id}/roles", any(route_48))
        .route("/api/webhooks/{config_id}/detail", any(route_49))
        .route("/audit", any(route_50))
        .route("/auth/entra/callback", any(route_51))
        .route("/auth/entra/login", any(route_52))
        .route("/customer-webhooks", any(route_53))
        .route("/customer-webhooks/new", any(route_54))
        .route("/customer-webhooks/{webhook_id}/deliveries", any(route_55))
        .route(
            "/customer-webhooks/{webhook_id}/deliveries/clear",
            any(route_56),
        )
        .route("/customer-webhooks/{webhook_id}/edit", any(route_57))
        .route(
            "/customer-webhooks/{webhook_id}/targets/{target_index}/reveal",
            any(route_58),
        )
        .route("/customer-webhooks/{webhook_id}/test", any(route_59))
        .route("/customer-webhooks/{webhook_id}/toggle", any(route_60))
        .route("/endpoint/archive/{config_id}", any(route_61))
        .route("/endpoint/bulk/archive", any(route_62))
        .route("/endpoint/bulk/export", any(route_63))
        .route("/endpoint/bulk/pause", any(route_64))
        .route("/endpoint/bulk/resume", any(route_65))
        .route("/endpoint/bulk/update", any(route_66))
        .route("/endpoint/clone/{config_id}", any(route_67))
        .route("/endpoint/dry-run-llm/status/{task_id}", any(route_68))
        .route("/endpoint/dry-run-llm/{config_id}", any(route_69))
        .route("/endpoint/dry-run/{config_id}", any(route_70))
        .route("/endpoint/edit/{config_id}", any(route_71))
        .route("/endpoint/export/{config_id}", any(route_72))
        .route("/endpoint/import", any(route_73))
        .route("/endpoint/new", any(route_74))
        .route("/endpoint/quick-update/{config_id}", any(route_75))
        .route("/endpoint/reorder", any(route_76))
        .route("/endpoint/restore/{config_id}", any(route_77))
        .route("/endpoint/rotate-token/{config_id}", any(route_78))
        .route("/endpoint/test/{config_id}", any(route_79))
        .route("/endpoint/toggle-pin/{config_id}", any(route_80))
        .route("/endpoint/toggle/{config_id}", any(route_81))
        .route("/endpoint/token/{config_id}", any(route_82))
        .route("/favicon.ico", any(route_83))
        .route("/health", any(route_84))
        .route("/health/llm", any(route_85))
        .route("/health/services", any(route_86))
        .route("/history", any(route_87))
        .route("/history/bulk-delete", any(route_88))
        .route("/history/delete-all", any(route_89))
        .route("/history/delete/{log_id}", any(route_90))
        .route("/history/replay/{log_id}", any(route_91))
        .route("/login", any(route_92))
        .route("/logout", any(route_93))
        .route("/metrics", any(route_94))
        .route("/readyz", any(route_95))
        .route("/settings", any(route_96))
        .route("/settings/2fa/disable", any(route_97))
        .route("/settings/2fa/setup", any(route_98))
        .route("/settings/account", any(route_99))
        .route("/settings/account/password", any(route_100))
        .route("/settings/account/sessions/revoke-others", any(route_101))
        .route(
            "/settings/account/sessions/{session_id}/revoke",
            any(route_102),
        )
        .route("/settings/identity", any(route_103))
        .route("/settings/update", any(route_104))
        .route("/socket.io/", any(route_105))
        .route("/socket.io/{*rest}", any(route_106))
        .route("/static/{*filename}", any(route_107))
        .route("/tenantmap", any(route_108))
        .route("/tenantmap/add", any(route_109))
        .route("/tenantmap/delete/undo", any(route_110))
        .route("/tenantmap/delete/{mapping_id}", any(route_111))
        .route("/tenantmap/edit/{mapping_id}", any(route_112))
        .route("/w/{config_id}", any(route_113))
        .route("/webhooks", any(route_114))
        .route("/webhooks/{config_id}", any(route_115))
        .fallback(fallback)
}

async fn fallback(req: Request) -> Response {
    hookwise_core::handle("*", HashMap::new(), req).await
}

async fn route_1(req: Request) -> Response {
    hookwise_core::handle("/", HashMap::new(), req).await
}

async fn route_2(req: Request) -> Response {
    hookwise_core::handle("/admin/backup", HashMap::new(), req).await
}

async fn route_3(req: Request) -> Response {
    hookwise_core::handle("/admin/clear-cache", HashMap::new(), req).await
}

async fn route_4(req: Request) -> Response {
    hookwise_core::handle("/admin/generate-api-key", HashMap::new(), req).await
}

async fn route_5(req: Request) -> Response {
    hookwise_core::handle("/admin/llm-test", HashMap::new(), req).await
}

async fn route_6(req: Request) -> Response {
    hookwise_core::handle(
        "/admin/llm-test/status/{task_id}",
        path_params("/admin/llm-test/status/{task_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_7(req: Request) -> Response {
    hookwise_core::handle("/admin/maintenance", HashMap::new(), req).await
}

async fn route_8(req: Request) -> Response {
    hookwise_core::handle("/admin/restore", HashMap::new(), req).await
}

async fn route_9(req: Request) -> Response {
    hookwise_core::handle(
        "/api/activity/events/{log_id}/annotation",
        path_params("/api/activity/events/{log_id}/annotation", req.uri().path()),
        req,
    )
    .await
}

async fn route_10(req: Request) -> Response {
    hookwise_core::handle("/api/activity/history", HashMap::new(), req).await
}

async fn route_11(req: Request) -> Response {
    hookwise_core::handle("/api/activity/stream", HashMap::new(), req).await
}

async fn route_12(req: Request) -> Response {
    hookwise_core::handle("/api/activity/trigger-timeout-check", HashMap::new(), req).await
}

async fn route_13(req: Request) -> Response {
    hookwise_core::handle("/api/cw/boards", HashMap::new(), req).await
}

async fn route_14(req: Request) -> Response {
    hookwise_core::handle("/api/cw/companies", HashMap::new(), req).await
}

async fn route_15(req: Request) -> Response {
    hookwise_core::handle(
        "/api/cw/items/{board_id}",
        path_params("/api/cw/items/{board_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_16(req: Request) -> Response {
    hookwise_core::handle("/api/cw/priorities", HashMap::new(), req).await
}

async fn route_17(req: Request) -> Response {
    hookwise_core::handle(
        "/api/cw/statuses/{board_id}",
        path_params("/api/cw/statuses/{board_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_18(req: Request) -> Response {
    hookwise_core::handle(
        "/api/cw/subtypes/{board_id}",
        path_params("/api/cw/subtypes/{board_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_19(req: Request) -> Response {
    hookwise_core::handle(
        "/api/cw/types/{board_id}",
        path_params("/api/cw/types/{board_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_20(req: Request) -> Response {
    hookwise_core::handle("/api/dashboard/analytics", HashMap::new(), req).await
}

async fn route_21(req: Request) -> Response {
    hookwise_core::handle("/api/dashboard/overview", HashMap::new(), req).await
}

async fn route_22(req: Request) -> Response {
    hookwise_core::handle("/api/dashboard/preferences", HashMap::new(), req).await
}

async fn route_23(req: Request) -> Response {
    hookwise_core::handle("/api/debug/process", HashMap::new(), req).await
}

async fn route_24(req: Request) -> Response {
    hookwise_core::handle("/api/endpoints/summary", HashMap::new(), req).await
}

async fn route_25(req: Request) -> Response {
    hookwise_core::handle("/api/entra/settings", HashMap::new(), req).await
}

async fn route_26(req: Request) -> Response {
    hookwise_core::handle("/api/feedback", HashMap::new(), req).await
}

async fn route_27(req: Request) -> Response {
    hookwise_core::handle("/api/health/llm", HashMap::new(), req).await
}

async fn route_28(req: Request) -> Response {
    hookwise_core::handle("/api/history/advanced", HashMap::new(), req).await
}

async fn route_29(req: Request) -> Response {
    hookwise_core::handle("/api/history/dlq/replay", HashMap::new(), req).await
}

async fn route_30(req: Request) -> Response {
    hookwise_core::handle("/api/history/operations", HashMap::new(), req).await
}

async fn route_31(req: Request) -> Response {
    hookwise_core::handle("/api/history/saved-searches", HashMap::new(), req).await
}

async fn route_32(req: Request) -> Response {
    hookwise_core::handle(
        "/api/history/saved-searches/{search_id}",
        path_params("/api/history/saved-searches/{search_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_33(req: Request) -> Response {
    hookwise_core::handle(
        "/api/history/{log_id}/diagnostics",
        path_params("/api/history/{log_id}/diagnostics", req.uri().path()),
        req,
    )
    .await
}

async fn route_34(req: Request) -> Response {
    hookwise_core::handle(
        "/api/history/{log_id}/replay-edits",
        path_params("/api/history/{log_id}/replay-edits", req.uri().path()),
        req,
    )
    .await
}

async fn route_35(req: Request) -> Response {
    hookwise_core::handle(
        "/api/history/{log_id}/retry",
        path_params("/api/history/{log_id}/retry", req.uri().path()),
        req,
    )
    .await
}

async fn route_36(req: Request) -> Response {
    hookwise_core::handle(
        "/api/logs/{log_id}/replay",
        path_params("/api/logs/{log_id}/replay", req.uri().path()),
        req,
    )
    .await
}

async fn route_37(req: Request) -> Response {
    hookwise_core::handle("/api/permissions", HashMap::new(), req).await
}

async fn route_38(req: Request) -> Response {
    hookwise_core::handle("/api/roles", HashMap::new(), req).await
}

async fn route_39(req: Request) -> Response {
    hookwise_core::handle(
        "/api/roles/{role_id}",
        path_params("/api/roles/{role_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_40(req: Request) -> Response {
    hookwise_core::handle("/api/stats", HashMap::new(), req).await
}

async fn route_41(req: Request) -> Response {
    hookwise_core::handle("/api/stats/history", HashMap::new(), req).await
}

async fn route_42(req: Request) -> Response {
    hookwise_core::handle("/api/users", HashMap::new(), req).await
}

async fn route_43(req: Request) -> Response {
    hookwise_core::handle(
        "/api/users/{user_id}",
        path_params("/api/users/{user_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_44(req: Request) -> Response {
    hookwise_core::handle(
        "/api/users/{user_id}/authorization-override",
        path_params(
            "/api/users/{user_id}/authorization-override",
            req.uri().path(),
        ),
        req,
    )
    .await
}

async fn route_45(req: Request) -> Response {
    hookwise_core::handle(
        "/api/users/{user_id}/entra-binding",
        path_params("/api/users/{user_id}/entra-binding", req.uri().path()),
        req,
    )
    .await
}

async fn route_46(req: Request) -> Response {
    hookwise_core::handle(
        "/api/users/{user_id}/mfa",
        path_params("/api/users/{user_id}/mfa", req.uri().path()),
        req,
    )
    .await
}

async fn route_47(req: Request) -> Response {
    hookwise_core::handle(
        "/api/users/{user_id}/password",
        path_params("/api/users/{user_id}/password", req.uri().path()),
        req,
    )
    .await
}

async fn route_48(req: Request) -> Response {
    hookwise_core::handle(
        "/api/users/{user_id}/roles",
        path_params("/api/users/{user_id}/roles", req.uri().path()),
        req,
    )
    .await
}

async fn route_49(req: Request) -> Response {
    hookwise_core::handle(
        "/api/webhooks/{config_id}/detail",
        path_params("/api/webhooks/{config_id}/detail", req.uri().path()),
        req,
    )
    .await
}

async fn route_50(req: Request) -> Response {
    hookwise_core::handle("/audit", HashMap::new(), req).await
}

async fn route_51(req: Request) -> Response {
    hookwise_core::handle("/auth/entra/callback", HashMap::new(), req).await
}

async fn route_52(req: Request) -> Response {
    hookwise_core::handle("/auth/entra/login", HashMap::new(), req).await
}

async fn route_53(req: Request) -> Response {
    hookwise_core::handle("/customer-webhooks", HashMap::new(), req).await
}

async fn route_54(req: Request) -> Response {
    hookwise_core::handle("/customer-webhooks/new", HashMap::new(), req).await
}

async fn route_55(req: Request) -> Response {
    hookwise_core::handle(
        "/customer-webhooks/{webhook_id}/deliveries",
        path_params(
            "/customer-webhooks/{webhook_id}/deliveries",
            req.uri().path(),
        ),
        req,
    )
    .await
}

async fn route_56(req: Request) -> Response {
    hookwise_core::handle(
        "/customer-webhooks/{webhook_id}/deliveries/clear",
        path_params(
            "/customer-webhooks/{webhook_id}/deliveries/clear",
            req.uri().path(),
        ),
        req,
    )
    .await
}

async fn route_57(req: Request) -> Response {
    hookwise_core::handle(
        "/customer-webhooks/{webhook_id}/edit",
        path_params("/customer-webhooks/{webhook_id}/edit", req.uri().path()),
        req,
    )
    .await
}

async fn route_58(req: Request) -> Response {
    hookwise_core::handle(
        "/customer-webhooks/{webhook_id}/targets/{target_index}/reveal",
        path_params(
            "/customer-webhooks/{webhook_id}/targets/{target_index}/reveal",
            req.uri().path(),
        ),
        req,
    )
    .await
}

async fn route_59(req: Request) -> Response {
    hookwise_core::handle(
        "/customer-webhooks/{webhook_id}/test",
        path_params("/customer-webhooks/{webhook_id}/test", req.uri().path()),
        req,
    )
    .await
}

async fn route_60(req: Request) -> Response {
    hookwise_core::handle(
        "/customer-webhooks/{webhook_id}/toggle",
        path_params("/customer-webhooks/{webhook_id}/toggle", req.uri().path()),
        req,
    )
    .await
}

async fn route_61(req: Request) -> Response {
    hookwise_core::handle(
        "/endpoint/archive/{config_id}",
        path_params("/endpoint/archive/{config_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_62(req: Request) -> Response {
    hookwise_core::handle("/endpoint/bulk/archive", HashMap::new(), req).await
}

async fn route_63(req: Request) -> Response {
    hookwise_core::handle("/endpoint/bulk/export", HashMap::new(), req).await
}

async fn route_64(req: Request) -> Response {
    hookwise_core::handle("/endpoint/bulk/pause", HashMap::new(), req).await
}

async fn route_65(req: Request) -> Response {
    hookwise_core::handle("/endpoint/bulk/resume", HashMap::new(), req).await
}

async fn route_66(req: Request) -> Response {
    hookwise_core::handle("/endpoint/bulk/update", HashMap::new(), req).await
}

async fn route_67(req: Request) -> Response {
    hookwise_core::handle(
        "/endpoint/clone/{config_id}",
        path_params("/endpoint/clone/{config_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_68(req: Request) -> Response {
    hookwise_core::handle(
        "/endpoint/dry-run-llm/status/{task_id}",
        path_params("/endpoint/dry-run-llm/status/{task_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_69(req: Request) -> Response {
    hookwise_core::handle(
        "/endpoint/dry-run-llm/{config_id}",
        path_params("/endpoint/dry-run-llm/{config_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_70(req: Request) -> Response {
    hookwise_core::handle(
        "/endpoint/dry-run/{config_id}",
        path_params("/endpoint/dry-run/{config_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_71(req: Request) -> Response {
    hookwise_core::handle(
        "/endpoint/edit/{config_id}",
        path_params("/endpoint/edit/{config_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_72(req: Request) -> Response {
    hookwise_core::handle(
        "/endpoint/export/{config_id}",
        path_params("/endpoint/export/{config_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_73(req: Request) -> Response {
    hookwise_core::handle("/endpoint/import", HashMap::new(), req).await
}

async fn route_74(req: Request) -> Response {
    hookwise_core::handle("/endpoint/new", HashMap::new(), req).await
}

async fn route_75(req: Request) -> Response {
    hookwise_core::handle(
        "/endpoint/quick-update/{config_id}",
        path_params("/endpoint/quick-update/{config_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_76(req: Request) -> Response {
    hookwise_core::handle("/endpoint/reorder", HashMap::new(), req).await
}

async fn route_77(req: Request) -> Response {
    hookwise_core::handle(
        "/endpoint/restore/{config_id}",
        path_params("/endpoint/restore/{config_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_78(req: Request) -> Response {
    hookwise_core::handle(
        "/endpoint/rotate-token/{config_id}",
        path_params("/endpoint/rotate-token/{config_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_79(req: Request) -> Response {
    hookwise_core::handle(
        "/endpoint/test/{config_id}",
        path_params("/endpoint/test/{config_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_80(req: Request) -> Response {
    hookwise_core::handle(
        "/endpoint/toggle-pin/{config_id}",
        path_params("/endpoint/toggle-pin/{config_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_81(req: Request) -> Response {
    hookwise_core::handle(
        "/endpoint/toggle/{config_id}",
        path_params("/endpoint/toggle/{config_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_82(req: Request) -> Response {
    hookwise_core::handle(
        "/endpoint/token/{config_id}",
        path_params("/endpoint/token/{config_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_83(req: Request) -> Response {
    hookwise_core::handle("/favicon.ico", HashMap::new(), req).await
}

async fn route_84(req: Request) -> Response {
    hookwise_core::handle("/health", HashMap::new(), req).await
}

async fn route_85(req: Request) -> Response {
    hookwise_core::handle("/health/llm", HashMap::new(), req).await
}

async fn route_86(req: Request) -> Response {
    hookwise_core::handle("/health/services", HashMap::new(), req).await
}

async fn route_87(req: Request) -> Response {
    hookwise_core::handle("/history", HashMap::new(), req).await
}

async fn route_88(req: Request) -> Response {
    hookwise_core::handle("/history/bulk-delete", HashMap::new(), req).await
}

async fn route_89(req: Request) -> Response {
    hookwise_core::handle("/history/delete-all", HashMap::new(), req).await
}

async fn route_90(req: Request) -> Response {
    hookwise_core::handle(
        "/history/delete/{log_id}",
        path_params("/history/delete/{log_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_91(req: Request) -> Response {
    hookwise_core::handle(
        "/history/replay/{log_id}",
        path_params("/history/replay/{log_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_92(req: Request) -> Response {
    hookwise_core::handle("/login", HashMap::new(), req).await
}

async fn route_93(req: Request) -> Response {
    hookwise_core::handle("/logout", HashMap::new(), req).await
}

async fn route_94(req: Request) -> Response {
    hookwise_core::handle("/metrics", HashMap::new(), req).await
}

async fn route_95(req: Request) -> Response {
    hookwise_core::handle("/readyz", HashMap::new(), req).await
}

async fn route_96(req: Request) -> Response {
    hookwise_core::handle("/settings", HashMap::new(), req).await
}

async fn route_97(req: Request) -> Response {
    hookwise_core::handle("/settings/2fa/disable", HashMap::new(), req).await
}

async fn route_98(req: Request) -> Response {
    hookwise_core::handle("/settings/2fa/setup", HashMap::new(), req).await
}

async fn route_99(req: Request) -> Response {
    hookwise_core::handle("/settings/account", HashMap::new(), req).await
}

async fn route_100(req: Request) -> Response {
    hookwise_core::handle("/settings/account/password", HashMap::new(), req).await
}

async fn route_101(req: Request) -> Response {
    hookwise_core::handle(
        "/settings/account/sessions/revoke-others",
        HashMap::new(),
        req,
    )
    .await
}

async fn route_102(req: Request) -> Response {
    hookwise_core::handle(
        "/settings/account/sessions/{session_id}/revoke",
        path_params(
            "/settings/account/sessions/{session_id}/revoke",
            req.uri().path(),
        ),
        req,
    )
    .await
}

async fn route_103(req: Request) -> Response {
    hookwise_core::handle("/settings/identity", HashMap::new(), req).await
}

async fn route_104(req: Request) -> Response {
    hookwise_core::handle("/settings/update", HashMap::new(), req).await
}

async fn route_105(req: Request) -> Response {
    hookwise_core::handle("/socket.io/", HashMap::new(), req).await
}

async fn route_106(req: Request) -> Response {
    hookwise_core::handle(
        "/socket.io/{*rest}",
        path_params("/socket.io/{*rest}", req.uri().path()),
        req,
    )
    .await
}

async fn route_107(req: Request) -> Response {
    hookwise_core::handle(
        "/static/{*filename}",
        path_params("/static/{*filename}", req.uri().path()),
        req,
    )
    .await
}

async fn route_108(req: Request) -> Response {
    hookwise_core::handle("/tenantmap", HashMap::new(), req).await
}

async fn route_109(req: Request) -> Response {
    hookwise_core::handle("/tenantmap/add", HashMap::new(), req).await
}

async fn route_110(req: Request) -> Response {
    hookwise_core::handle("/tenantmap/delete/undo", HashMap::new(), req).await
}

async fn route_111(req: Request) -> Response {
    hookwise_core::handle(
        "/tenantmap/delete/{mapping_id}",
        path_params("/tenantmap/delete/{mapping_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_112(req: Request) -> Response {
    hookwise_core::handle(
        "/tenantmap/edit/{mapping_id}",
        path_params("/tenantmap/edit/{mapping_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_113(req: Request) -> Response {
    hookwise_core::handle(
        "/w/{config_id}",
        path_params("/w/{config_id}", req.uri().path()),
        req,
    )
    .await
}

async fn route_114(req: Request) -> Response {
    hookwise_core::handle("/webhooks", HashMap::new(), req).await
}

async fn route_115(req: Request) -> Response {
    hookwise_core::handle(
        "/webhooks/{config_id}",
        path_params("/webhooks/{config_id}", req.uri().path()),
        req,
    )
    .await
}
