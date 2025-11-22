//! Example: SQLx database integration with Axum state management

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use iron_core::db::{create_pool, DbConfig, DbError, DbResult, Pool, Repository};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
struct User {
    id: i64,
    email: String,
    name: String,
    active: bool,
}

#[derive(Debug, Deserialize)]
struct CreateUser {
    email: String,
    name: String,
}

struct UserRepository {
    pool: Pool,
}

#[async_trait::async_trait]
impl Repository for UserRepository {
    type Entity = User;
    type Id = i64;

    fn pool(&self) -> &Pool {
        &self.pool
    }

    fn table_name(&self) -> &str {
        "users"
    }
}

impl UserRepository {
    fn new(pool: Pool) -> Self {
        Self { pool }
    }

    async fn create(&self, req: CreateUser) -> DbResult<User> {
        let user = sqlx::query_as::<_, User>(
            r#"
            INSERT INTO users (email, name, active)
            VALUES ($1, $2, true)
            RETURNING id, email, name, active
            "#
        )
        .bind(req.email)
        .bind(req.name)
        .fetch_one(self.pool())
        .await?;

        Ok(user)
    }

    async fn find_by_email(&self, email: &str) -> DbResult<User> {
        sqlx::query_as::<_, User>(
            r#"
            SELECT id, email, name, active
            FROM users
            WHERE email = $1
            "#
        )
        .bind(email)
        .fetch_optional(self.pool())
        .await?
        .ok_or(DbError::NotFound)
    }
}

#[derive(Clone)]
struct AppState {
    db: Pool,
}

async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<User>, DbError> {
    let repo = UserRepository::new(state.db);
    let user = repo.find_by_id(id).await?;
    Ok(Json(user))
}

async fn create_user(
    State(state): State<AppState>,
    Json(req): Json<CreateUser>,
) -> Result<(StatusCode, Json<User>), DbError> {
    let repo = UserRepository::new(state.db);
    let user = repo.create(req).await?;
    Ok((StatusCode::CREATED, Json(user)))
}

async fn list_users(State(state): State<AppState>) -> Result<Json<Vec<User>>, DbError> {
    let repo = UserRepository::new(state.db);
    let users = repo.find_all().await?;
    Ok(Json(users))
}

async fn health_check(State(state): State<AppState>) -> Result<StatusCode, DbError> {
    iron_core::db::health_check(&state.db).await?;
    Ok(StatusCode::OK)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let db_config = DbConfig::from_env()?;
    let pool = create_pool(&db_config).await?;
    
    iron_core::db::health_check(&pool).await?;
    println!("Database connected");

    let state = AppState { db: pool };

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/users", get(list_users).post(create_user))
        .route("/users/:id", get(get_user))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("Server running on http://127.0.0.1:3000");
    
    axum::serve(listener, app).await?;

    Ok(())
}
