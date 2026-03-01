/// # ファイルのロードコア
/// Buriki-Systemのモジュールで、プロジェクトの状態をファイルから読み込む機能を提供する。
/// ファイル例は`buriki-system\Output\example.md`で確認できる。

use anyhow::{Result, anyhow, Context};
use std::fs;
use crate::model::ProjectData;
use super::project_load_version::load_latest_version;
use crate::about::FILE_VERSION;

/// ファイルからProjectDataを読み込む
pub fn load(path: &str) -> Result<ProjectData> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read file: {}", path))?;

    let version = read_version(&content)?;

    match version.as_str() {
        FILE_VERSION => load_latest_version(&content),
        "0.0.0" => load_latest_version(&content),
        _ => Err(anyhow!("Unsupported file version: {}", version)),
    }
}

/// ファイルのバージョンを読み取る関数
fn read_version(content: &str) -> Result<String> {
    let lines: Vec<&str> = content.lines().collect();

    // YAMLフロントマターの存在を確認
    if lines.len() < 3 || lines[0] != "---" {
        return Err(anyhow!("Invalid file format: missing YAML front matter"));
    }

    // versionを探す
    for (i, line) in lines.iter().enumerate() {
        if i == 0 { continue; } // 最初の "---" をスキップ
        if *line == "---" { break; } // 終わりの "---" で終了

        if line.starts_with("version:") {
            let version = line.trim_start_matches("version:")
                .trim()
                .to_string();
            return Ok(version);
        }
    }

    Err(anyhow!("Version not found in YAML front matter"))
}