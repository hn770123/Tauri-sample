use serde::{Deserialize, Serialize};

/// メッセージモデル
/// 掲示板に表示されるメッセージを表します。
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Message {
    pub id: i32,
    pub content: String,
    pub author: String,
    pub created_at: String,
}

/// ユーザー認証リクエスト
/// ログイン時に使用されます。
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
}
