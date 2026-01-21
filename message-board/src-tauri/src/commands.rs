use tauri::State;
use crate::db::Database;
use crate::models::{Message, LoginRequest};
use std::sync::Arc;

/// データベースの状態管理用型エイリアス
pub type DbState = Arc<dyn Database>;

/// ログイン処理を行うコマンド
/// フロントエンドから呼び出されます。
#[tauri::command]
pub async fn login(
    state: State<'_, DbState>,
    username: String,
) -> Result<bool, String> {
    state.login(&username).await.map_err(|e| e.to_string())
}

/// メッセージ一覧を取得するコマンド
#[tauri::command]
pub async fn get_messages(
    state: State<'_, DbState>,
) -> Result<Vec<Message>, String> {
    state.get_messages().await.map_err(|e| e.to_string())
}

/// メッセージを投稿するコマンド
#[tauri::command]
pub async fn post_message(
    state: State<'_, DbState>,
    content: String,
    author: String,
) -> Result<(), String> {
    state.post_message(&content, &author).await.map_err(|e| e.to_string())
}
