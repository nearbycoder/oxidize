use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_app_and_laravel_version(app: Application) {
    app.get("/api/version").await.assert_ok().assert_json(json!({
        "app": "Oxidize",
        "laravel": laravel::VERSION,
        "mcp_protocol": "2025-03-26",
    }));
}

#[laravel::test]
async fn the_health_check_responds_ok(app: Application) {
    app.get("/up").await.assert_ok();
}
