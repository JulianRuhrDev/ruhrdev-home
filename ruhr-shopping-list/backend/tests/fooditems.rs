use axum::Router;
use axum::body::Body;
use axum::body::to_bytes;
use axum::http::Request;
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::response::Response;
use ruhr_shopping_infra::PgFoodItems;
use ruhr_shopping_rest_api::router;
use serde_json::Value;
use serde_json::json;
use sqlx::PgPool;
use tower::ServiceExt;

async fn get_food_items(app: Router) -> Response {
    let request = Request::get("/fooditems").body(Body::empty()).unwrap();
    app.oneshot(request).await.unwrap()
}

async fn food_items_json(app: Router) -> Value {
    let response = get_food_items(app).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[CONTENT_TYPE], "application/json");
    let body = to_bytes(response.into_body(), 4096).await.unwrap();
    serde_json::from_slice(&body).unwrap()
}

#[sqlx::test(migrator = "ruhr_shopping_infra::MIGRATOR")]
async fn lists_food_items_from_the_migrated_database(pool: PgPool) {
    let app = router(PgFoodItems(pool.clone()));
    assert_eq!(food_items_json(app.clone()).await, json!([]));

    sqlx::query("INSERT INTO food_items (name) VALUES ('Milch'), ('Brot')")
        .execute(&pool)
        .await
        .unwrap();

    assert_eq!(food_items_json(app).await, json!([{"name": "Brot"}, {"name": "Milch"}]));
}

#[sqlx::test(migrator = "ruhr_shopping_infra::MIGRATOR")]
async fn reports_a_database_failure_instead_of_an_empty_list(pool: PgPool) {
    pool.close().await;
    let response = get_food_items(router(PgFoodItems(pool))).await;
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
}
