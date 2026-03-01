/// version0.0.0の保存システム

use anyhow::Result;
use std::fs::File;
use std::io::{Write,BufWriter};
use crate::model::{ProjectData, ScriptLine};

/// 最新バージョンの保存システム（version0.0.0）
pub fn save_latest_version(data: &ProjectData, path: &str) -> Result<()> {
    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);

    // YAMLフロントマター
    writeln!(writer, "---")?;
    writeln!(writer, "version: {}", data.version)?;
    writeln!(writer, "---\n")?;

    // # 脚本名
    writeln!(writer, "# {}", data.scenario.title)?;
    writeln!(writer, "## 脚本家")?;
    writeln!(writer, "{}", data.scenario.author)?;
    writeln!(writer, "## 簡略")?;
    writeln!(writer, "{}", data.scenario.simple_description)?;
    writeln!(writer, "## 詳細")?;
    writeln!(writer, "{}", data.scenario.detailed_description)?;
    writeln!(writer)?;

    // # 登場人物
    writeln!(writer, "# 登場人物")?;
    for character in data.characters.characters.iter() {
        writeln!(writer, "## {}", character.name)?;
        if !character.actor.is_empty() {
            writeln!(writer, "### 役者")?;
            writeln!(writer, "{}", character.actor)?;
        }
        if !character.simple_description.is_empty() {
            writeln!(writer, "### 簡略")?;
            writeln!(writer, "{}", character.simple_description)?;
        }
        if !character.detailed_description.is_empty() {
            writeln!(writer, "### 詳細")?;
            writeln!(writer, "{}", character.detailed_description)?;
        }
    }
    writeln!(writer)?;

    // # チャプター
    writeln!(writer, "# チャプター")?;
    for chapter in data.chapters.chapters.iter() {
        writeln!(writer, "## {}", chapter.title)?;
        if !chapter.simple_description.is_empty() {
            writeln!(writer, "### 簡略")?;
            writeln!(writer, "{}", chapter.simple_description)?;
        }
        if !chapter.detailed_description.is_empty() {
            writeln!(writer, "### 詳細")?;
            writeln!(writer, "{}", chapter.detailed_description)?;
        }
    }
    writeln!(writer)?;

    // # シナリオ
    writeln!(writer, "# シナリオ")?;

    // 現在のチャプターを追跡
    let mut current_chapter = String::new();

    for line in data.lines.lines.iter() {
        match line {
            ScriptLine::Chapter(_) => {
                // チャプターIDからチャプター名を取得
                let chapter_id = line.get_id();
                if let Some(chapter) = data.chapters.chapters.iter().find(|c| c.id == chapter_id) {
                    if current_chapter != chapter.title {
                        current_chapter = chapter.title.clone();
                        writeln!(writer, "## {}", current_chapter)?;
                    }
                }
            },
            ScriptLine::Dialogue(dialogue) => {
                // キャラクターIDからキャラクター名を取得
                if let Some(character) = data.characters.characters.iter().find(|c| c.id == dialogue.id) {
                    writeln!(writer, "{}：{}", character.name, dialogue.text)?;
                }
            },
            ScriptLine::Narration(narration) => {
                writeln!(writer, "ナレーション：{}", narration.text)?;
            },
            ScriptLine::StageDirection(stage_direction) => {
                writeln!(writer, "ト書き：{}", stage_direction.text)?;
            },
            ScriptLine::Bgm(bgm) => {
                writeln!(writer, "BGM：[{}]({})", bgm.description, bgm.file_path.display())?;
            },
            ScriptLine::Se(se) => {
                writeln!(writer, "SE：[{}]({})", se.description, se.file_path.display())?;
            },
            ScriptLine::None => {},
        }
    }

    writer.flush()?;
    Ok(())
}