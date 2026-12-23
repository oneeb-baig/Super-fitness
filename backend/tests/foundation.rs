use std::collections::BTreeMap;

use laravel::db::DatabaseManager;
use laravel::testing::prelude::*;

#[laravel::test]
async fn health_check_is_available(app: Application) {
    app.get("/up")
        .await
        .assert_ok()
        .assert_see("Application up");
}

#[laravel::test]
async fn version_endpoint_returns_json(app: Application) {
    let expected = BTreeMap::from([
        ("name", "super-fitness"),
        ("version", env!("CARGO_PKG_VERSION")),
    ]);

    app.get("/api/version")
        .await
        .assert_ok()
        .assert_header("content-type", "application/json")
        .assert_json(expected);
}

#[laravel::test]
async fn unknown_api_routes_return_json_not_found(app: Application) {
    let expected = BTreeMap::from([("message", "Not Found")]);

    app.get("/api/missing")
        .await
        .assert_not_found()
        .assert_json(expected);
}

#[laravel::test]
async fn sqlite_driver_executes_queries_in_memory(app: Application) -> laravel::Result<()> {
    let manager = app.resolve::<DatabaseManager>().await;
    let connection = manager.default_connection()?;
    let result = connection.query("SELECT 1").scalar::<i64>().await?;

    assert_eq!(result, Some(1));

    Ok(())
}
