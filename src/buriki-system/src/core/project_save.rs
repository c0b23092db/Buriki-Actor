/// # ファイルのセーブコア
/// Buriki-Systemのモジュールで、プロジェクトの状態をファイルに保存する機能を提供する。
/// ファイル例は`buriki-system\Output\example.md`で確認できる。

use anyhow::{Result,anyhow};
use crate::core::project_save_version::save_latest_version;
use crate::model::ProjectData;
use crate::about::FILE_VERSION;

pub fn save(data: &ProjectData, path: &str) -> Result<()> {
    match data.version {
        FILE_VERSION => save_latest_version(data, path),
        "0.0.0" => save_latest_version(data, path),
        _ => Err(anyhow!("Unsupported file version: {}", data.version)),
    }
}
