use async_trait::async_trait;
use crate::models::Message;
use anyhow::Result;

pub mod sqlite;
pub mod mssql;

/// データベース操作のトレイト
/// SQLiteとSQL Serverの共通インターフェースを定義します。
#[async_trait]
pub trait Database: Send + Sync {
    /// 初期化処理（テーブル作成など）
    async fn init(&self) -> Result<()>;
    /// ログイン処理
    async fn login(&self, username: &str) -> Result<bool>;
    /// メッセージ一覧取得
    async fn get_messages(&self) -> Result<Vec<Message>>;
    /// メッセージ投稿
    async fn post_message(&self, content: &str, author: &str) -> Result<()>;
}

/// データベースの種類
#[derive(Debug, Clone, Copy)]
pub enum DbType {
    Sqlite,
    Mssql,
}
