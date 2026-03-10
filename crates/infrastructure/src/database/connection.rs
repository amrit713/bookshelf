use sqlx::{Pool, Postgres};

pub async fn create_pool(database_url: &str) -> Pool<Postgres> {
    Pool::<Postgres>::connect(database_url)
        .await
        .expect("Failed to connect DB")
}
