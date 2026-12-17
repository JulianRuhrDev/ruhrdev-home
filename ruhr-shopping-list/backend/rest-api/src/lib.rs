use axum::Json;
use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use ruhr_shopping_core::FoodItemRepository;
use serde::Serialize;

pub fn router<R>(repository: R) -> Router
where
    R: FoodItemRepository + Clone + Send + Sync + 'static,
{
    Router::new().route("/fooditems", get(list_food_items::<R>)).with_state(repository)
}

#[derive(Serialize)]
struct FoodItemResponse {
    name: String,
}

async fn list_food_items<R: FoodItemRepository>(
    State(repository): State<R>,
) -> Result<Json<Vec<FoodItemResponse>>, StatusCode> {
    let items = repository.list_food_items().await.map_err(|error| {
        eprintln!("Failed to load food items: {error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json(items.into_iter().map(|item| FoodItemResponse { name: item.name }).collect()))
}
