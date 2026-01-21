use async_trait::async_trait;
use crate::models::Message;
use anyhow::Result;
use super::Database;
use tiberius::Config;
use deadpool_tiberius::{Manager, Pool};
use std::env;

/// SQL Serverデータベースの実装
pub struct MssqlDatabase {
    pool: Pool,
}

impl MssqlDatabase {
    /// 新しいインスタンスを作成します。
    pub async fn new(connection_string: &str) -> Result<Self> {
        let config = Config::from_ado_string(connection_string)?;
        let manager = Manager::new(config);
        let pool = Pool::builder(manager).max_size(10).build().unwrap();
        Ok(Self { pool })
    }
}

#[async_trait]
impl Database for MssqlDatabase {
    async fn init(&self) -> Result<()> {
        let mut client = self.pool.get().await?;

        // UsersテーブルとMessagesテーブルを作成
        client.execute(
            r#"
            IF NOT EXISTS (SELECT * FROM sysobjects WHERE name='messages' and xtype='U')
            CREATE TABLE messages (
                id INT IDENTITY(1,1) PRIMARY KEY,
                content NVARCHAR(MAX) NOT NULL,
                author NVARCHAR(255) NOT NULL,
                created_at DATETIME DEFAULT GETDATE()
            );
            "#,
            &[]
        ).await?;

         client.execute(
            r#"
            IF NOT EXISTS (SELECT * FROM sysobjects WHERE name='users' and xtype='U')
            CREATE TABLE users (
                username NVARCHAR(255) PRIMARY KEY
            );
            "#,
            &[]
        ).await?;

        // デフォルトユーザー
        client.execute(
            r#"
            IF NOT EXISTS (SELECT * FROM users WHERE username = 'admin')
            INSERT INTO users (username) VALUES ('admin');
            "#,
            &[]
        ).await?;

        Ok(())
    }

    async fn login(&self, username: &str) -> Result<bool> {
        let mut client = self.pool.get().await?;
        let stream = client.query("SELECT COUNT(*) FROM users WHERE username = @P1", &[&username]).await?;
        let row = stream.into_row().await?;
        if let Some(r) = row {
             let count: i32 = r.get(0).unwrap_or(0);
             return Ok(count > 0);
        }
        Ok(false)
    }

    async fn get_messages(&self) -> Result<Vec<Message>> {
        let mut client = self.pool.get().await?;
        let stream = client.query("SELECT id, content, author, created_at FROM messages ORDER BY created_at DESC", &[]).await?;
        let rows = stream.into_first_result().await?;

        let mut messages = Vec::new();
        for row in rows {
            let id: i32 = row.get("id").unwrap();
            let content: &str = row.get("content").unwrap_or("");
            let author: &str = row.get("author").unwrap_or("");

            // DateTime handling might vary. Assuming chrono::NaiveDateTime
            // Note: tiberius returns different types depending on column type.
            // If created_at is DATETIME, it maps to PrimitiveDateTime usually if time feature enabled?
            // Actually with `chrono` feature, it should be `chrono::NaiveDateTime`.

            let created_at_str = if let Some(dt) = row.get::<chrono::NaiveDateTime, _>("created_at") {
                dt.format("%Y-%m-%d %H:%M:%S").to_string()
            } else {
                "".to_string()
            };

            messages.push(Message {
                id,
                content: content.to_string(),
                author: author.to_string(),
                created_at: created_at_str,
            });
        }
        Ok(messages)
    }

    async fn post_message(&self, content: &str, author: &str) -> Result<()> {
        let mut client = self.pool.get().await?;
        client.execute("INSERT INTO messages (content, author) VALUES (@P1, @P2)", &[&content, &author]).await?;
        Ok(())
    }
}
