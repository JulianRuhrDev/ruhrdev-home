use ruhr_shopping_infra::MIGRATOR;
use ruhr_shopping_infra::PgFoodItems;
use ruhr_shopping_rest_api::router;
use sqlx::PgPool;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = std::env::var("DATABASE_URL")?;
    let pool = PgPool::connect(&database_url).await?;
    MIGRATOR.run(&pool).await?;

    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, router(PgFoodItems(pool))).await?;
    Ok(())
}
