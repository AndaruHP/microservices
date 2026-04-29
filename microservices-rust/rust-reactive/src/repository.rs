use sqlx::{Pool, Postgres};
use crate::models::{User, CreateUserRequest, UpdateUserRequest};
use uuid::Uuid;
use chrono::Utc;

pub struct UserRepository {
    pool: Pool<Postgres>,
}

impl UserRepository {
    pub fn new(pool: Pool<Postgres>) -> Self {
        Self { pool }
    }

    pub async fn create(&self, req: &CreateUserRequest) -> Result<User, sqlx::Error> {
        let id = Uuid::new_v4().to_string();
        let created_at = Utc::now().naive_utc();

        let row: (String, String, String, i32, chrono::NaiveDateTime) = sqlx::query_as(
            "INSERT INTO users (id, name, email, age, created_at) VALUES ($1, $2, $3, $4, $5) RETURNING id, name, email, age, created_at"
        )
        .bind(&id)
        .bind(&req.name)
        .bind(&req.email)
        .bind(req.age)
        .bind(created_at)
        .fetch_one(&self.pool)
        .await?;

        Ok(User { id: row.0, name: row.1, email: row.2, age: row.3, created_at: row.4 })
    }

    pub async fn get_by_id(&self, id: &str) -> Result<Option<User>, sqlx::Error> {
        let row: Option<(String, String, String, i32, chrono::NaiveDateTime)> = sqlx::query_as(
            "SELECT id, name, email, age, created_at FROM users WHERE id = $1"
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| User { id: r.0, name: r.1, email: r.2, age: r.3, created_at: r.4 }))
    }

    pub async fn update(&self, id: &str, req: &UpdateUserRequest) -> Result<Option<User>, sqlx::Error> {
        let row: Option<(String, String, String, i32, chrono::NaiveDateTime)> = sqlx::query_as(
            "UPDATE users SET name = COALESCE($2, name), email = COALESCE($3, email), age = COALESCE($4, age) WHERE id = $1 RETURNING id, name, email, age, created_at"
        )
        .bind(id)
        .bind(&req.name)
        .bind(&req.email)
        .bind(&req.age)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| User { id: r.0, name: r.1, email: r.2, age: r.3, created_at: r.4 }))
    }

    pub async fn delete(&self, id: &str) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn search(&self, query_str: &str) -> Result<Vec<User>, sqlx::Error> {
        let pattern = format!("%{}%", query_str);
        let rows: Vec<(String, String, String, i32, chrono::NaiveDateTime)> = sqlx::query_as(
            "SELECT id, name, email, age, created_at FROM users WHERE name ILIKE $1 OR email ILIKE $1"
        )
        .bind(&pattern)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|r| User { id: r.0, name: r.1, email: r.2, age: r.3, created_at: r.4 }).collect())
    }

    pub async fn count(&self) -> Result<i64, sqlx::Error> {
        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
            .fetch_one(&self.pool)
            .await?;

        Ok(count)
    }

    pub async fn get_all_stream(&self) -> Result<Vec<User>, sqlx::Error> {
        let rows: Vec<(String, String, String, i32, chrono::NaiveDateTime)> = sqlx::query_as(
            "SELECT id, name, email, age, created_at FROM users ORDER BY created_at DESC"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|r| User { id: r.0, name: r.1, email: r.2, age: r.3, created_at: r.4 }).collect())
    }

    pub async fn bulk_create(&self, requests: &[CreateUserRequest]) -> Result<Vec<User>, sqlx::Error> {
        let mut users = Vec::new();
        for req in requests {
            let user = self.create(req).await?;
            users.push(user);
        }
        Ok(users)
    }
}
