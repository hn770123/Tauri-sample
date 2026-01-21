mod db;
mod models;
mod commands;

use crate::db::{Database, SqliteDatabase, MssqlDatabase};
use crate::commands::{login, get_messages, post_message};
use std::env;
use std::sync::Arc;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .setup(|app| {
      // データベースの初期化
      let db: Arc<dyn Database> = tauri::async_runtime::block_on(async {
            let db_type = env::var("DB_TYPE").unwrap_or_else(|_| "sqlite".to_string());

            match db_type.as_str() {
                "mssql" => {
                    let url = env::var("DATABASE_URL").expect("DATABASE_URL must be set for mssql");
                    let db = MssqlDatabase::new(&url).await.expect("Failed to connect to MSSQL");
                    db.init().await.expect("Failed to init DB");
                    Arc::new(db)
                },
                _ => {
                    // デフォルトはSQLite
                    let url = env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:message_board.db".to_string());
                    let db = SqliteDatabase::new(&url).await.expect("Failed to connect to Sqlite");
                    db.init().await.expect("Failed to init DB");
                    Arc::new(db)
                }
            }
        });

        app.manage(db);

      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![login, get_messages, post_message])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
