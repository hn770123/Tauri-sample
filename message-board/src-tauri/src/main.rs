#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// アプリケーションのエントリーポイント
fn main() {
  app_lib::run();
}
