use ruhr_shopping_core::FoodItem;
use ruhr_shopping_core::FoodItemRepository;
use sqlx::PgPool;
use sqlx::migrate::Migrator;

pub static MIGRATOR: Migrator = sqlx::migrate!();

#[derive(Clone)]
pub struct PgFoodItems(pub PgPool);

impl FoodItemRepository for PgFoodItems {
    type Error = sqlx::Error;

    async fn list_food_items(&self) -> Result<Vec<FoodItem>, Self::Error> {
        let names = sqlx::query_scalar("SELECT name FROM food_items ORDER BY name")
            .fetch_all(&self.0)
            .await?;

        Ok(names.into_iter().map(|name| FoodItem { name }).collect())
    }
}
