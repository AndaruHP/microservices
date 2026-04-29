use sqlx::{Pool, Postgres};
use crate::models::User;

pub struct UserService {
    pool: Pool<Postgres>,
}

impl UserService {
    pub fn new(pool: Pool<Postgres>) -> Self {
        Self { pool }
    }

    pub async fn init_db(&self) -> Result<(), sqlx::Error> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS users (
                id VARCHAR(36) PRIMARY KEY,
                name VARCHAR(255) NOT NULL,
                email VARCHAR(255) NOT NULL UNIQUE,
                age INTEGER NOT NULL,
                created_at TIMESTAMP NOT NULL
            )"
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_non_blocking(&self) -> Result<Vec<User>, sqlx::Error> {
        let rows: Vec<(String, String, String, i32, chrono::NaiveDateTime)> = sqlx::query_as(
            "SELECT id, name, email, age, created_at FROM users ORDER BY created_at DESC"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|r| User { id: r.0, name: r.1, email: r.2, age: r.3, created_at: r.4 }).collect())
    }
}
