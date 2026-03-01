/// ファイルのPDF出力に関するモジュール

use anyhow::{Result,anyhow};
use crate::core::project_export_version::export_latest_version;
use crate::model::ProjectData;
use crate::about::FILE_VERSION;

pub fn export(data: &ProjectData, path: &str) -> Result<()> {
    match data.version {
        FILE_VERSION => export_latest_version(data, path),
        "0.0.0" => export_latest_version(data, path),
        _ => Err(anyhow!("Unsupported file version: {}", data.version)),
    }
}
