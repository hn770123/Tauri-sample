use async_trait::async_trait;
use sqlx::{sqlite::SqliteConnectOptions, ConnectOptions, Pool, Sqlite, Row};
use std::str::FromStr;
use crate::models::Message;
use anyhow::Result;
use super::Database;

/// SQLiteデータベースの実装
pub struct SqliteDatabase {
    pool: Pool<Sqlite>,
}

impl SqliteDatabase {
    /// 新しいインスタンスを作成します。
    pub async fn new(database_url: &str) -> Result<Self> {
        let options = SqliteConnectOptions::from_str(database_url)?
            .create_if_missing(true);

        let pool = sqlx::pool::PoolOptions::new()
            .connect_with(options)
            .await?;
        Ok(Self { pool })
    }
}

#[async_trait]
impl Database for SqliteDatabase {
    async fn init(&self) -> Result<()> {
        // テーブル作成
        // UsersテーブルとMessagesテーブルを作成
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS messages (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                content TEXT NOT NULL,
                author TEXT NOT NULL,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP
            );
            "#
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS users (
                username TEXT PRIMARY KEY
            );
            "#
        )
        .execute(&self.pool)
        .await?;

        // デフォルトユーザー
        sqlx::query("INSERT OR IGNORE INTO users (username) VALUES ('admin')")
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    async fn login(&self, username: &str) -> Result<bool> {
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE username = ?")
            .bind(username)
            .fetch_one(&self.pool)
            .await?;
        Ok(count > 0)
    }

    async fn get_messages(&self) -> Result<Vec<Message>> {
        let rows = sqlx::query("SELECT id, content, author, created_at FROM messages ORDER BY created_at DESC")
            .fetch_all(&self.pool)
            .await?;

        let messages = rows.iter().map(|row| {
             Message {
                 id: row.get::<i64, _>("id") as i32,
                 content: row.get("content"),
                 author: row.get("author"),
                 created_at: row.get("created_at"),
             }
        }).collect();
        Ok(messages)
    }

    async fn post_message(&self, content: &str, author: &str) -> Result<()> {
        sqlx::query("INSERT INTO messages (content, author) VALUES (?, ?)")
            .bind(content)
            .bind(author)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}
