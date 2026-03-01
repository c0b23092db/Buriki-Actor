/// # バージョン0.0.0のロード実装
/// 最新バージョンのファイル形式の解析をここに集約

use anyhow::Result;
use crate::model::{ProjectData, ScriptLine, Scenario, Character, Chapter};
use std::path::PathBuf;

/// バージョン0.0.0のファイルを読み込む
pub fn load_latest_version(content: &str) -> Result<ProjectData> {
    let mut project = ProjectData::new();
    let lines: Vec<&str> = content.lines().collect();

    let mut i = 0;

    // YAMLフロントマターをスキップ
    while i < lines.len() && lines[i] != "---" {
        i += 1;
    }
    i += 1; // 最初の "---" をスキップ
    while i < lines.len() && lines[i] != "---" {
        i += 1;
    }
    i += 1; // 2番目の "---" をスキップ

    // セクションごとにパース
    while i < lines.len() {
        let line = lines[i].trim();

        if line.starts_with("# ") {
            let section = line.trim_start_matches("# ");
            match section {
                "登場人物" | "キャラクター" => {
                    i = parse_characters(&lines, i + 1, &mut project)?;
                },
                "チャプター" => {
                    i = parse_chapters(&lines, i + 1, &mut project)?;
                },
                "シナリオ" => {
                    i = parse_script_lines(&lines, i + 1, &mut project)?;
                },
                _ => {
                    // その他は脚本名として扱う
                    project.scenario.title = section.to_string();
                    i = parse_scenario_info(&lines, i + 1, &mut project.scenario)?;
                },
            }
        } else {
            i += 1;
        }
    }

    Ok(project)
}

/// 脚本情報をパース
fn parse_scenario_info(lines: &[&str], start: usize, scenario: &mut Scenario) -> Result<usize> {
    let mut i = start;
    let mut current_field = String::new();

    while i < lines.len() {
        let line = lines[i].trim();

        // 次のセクションに到達したら終了
        if line.starts_with("# ") {
            break;
        }

        if line.starts_with("## ") {
            current_field = line.trim_start_matches("## ").to_string();
        } else if !line.is_empty() && !current_field.is_empty() {
            match current_field.as_str() {
                "脚本家" => {
                    scenario.author = line.to_string();
                },
                "簡略" => {
                    if !scenario.simple_description.is_empty() {
                        scenario.simple_description.push('\n');
                    }
                    scenario.simple_description.push_str(line);
                },
                "詳細" => {
                    if !scenario.detailed_description.is_empty() {
                        scenario.detailed_description.push('\n');
                    }
                    scenario.detailed_description.push_str(line);
                },
                _ => {},
            }
        }

        i += 1;
    }

    Ok(i)
}

/// キャラクター情報をパース
fn parse_characters(lines: &[&str], start: usize, project: &mut ProjectData) -> Result<usize> {
    let mut i = start;
    let mut current_character: Option<Character> = None;
    let mut current_field = String::new();

    while i < lines.len() {
        let line = lines[i].trim();

        // 次のセクションに到達したら終了
        if line.starts_with("# ") {
            if let Some(character) = current_character.take() {
                project.characters.push(character);
            }
            break;
        }

        if line.starts_with("## ") {
            // 前のキャラクターを保存
            if let Some(character) = current_character.take() {
                project.characters.push(character);
            }
            // 新しいキャラクターを作成
            let name = line.trim_start_matches("## ");
            current_character = Some(Character::new(name.to_string()));
            current_field.clear();
        } else if line.starts_with("### ") {
            current_field = line.trim_start_matches("### ").to_string();
        } else if !line.is_empty() && !current_field.is_empty() {
            if let Some(ref mut character) = current_character {
                match current_field.as_str() {
                    "役者" => {
                        if !character.actor.is_empty() {
                            character.actor.push('\n');
                        }
                        character.actor.push_str(line);
                    },
                    "簡略" => {
                        if !character.simple_description.is_empty() {
                            character.simple_description.push('\n');
                        }
                        character.simple_description.push_str(line);
                    },
                    "詳細" => {
                        if !character.detailed_description.is_empty() {
                            character.detailed_description.push('\n');
                        }
                        character.detailed_description.push_str(line);
                    },
                    _ => {},
                }
            }
        }

        i += 1;
    }

    // 最後のキャラクターを保存
    if let Some(character) = current_character.take() {
        project.characters.push(character);
    }

    Ok(i)
}

/// チャプター情報をパース
fn parse_chapters(lines: &[&str], start: usize, project: &mut ProjectData) -> Result<usize> {
    let mut i = start;
    let mut current_chapter: Option<Chapter> = None;
    let mut current_field = String::new();

    while i < lines.len() {
        let line = lines[i].trim();

        // 次のセクションに到達したら終了
        if line.starts_with("# ") {
            if let Some(chapter) = current_chapter.take() {
                project.chapters.push(chapter);
            }
            break;
        }

        if line.starts_with("## ") {
            // 前のチャプターを保存
            if let Some(chapter) = current_chapter.take() {
                project.chapters.push(chapter);
            }
            // 新しいチャプターを作成
            let title = line.trim_start_matches("## ");
            current_chapter = Some(Chapter::new(title.to_string()));
            current_field.clear();
        } else if line.starts_with("### ") {
            current_field = line.trim_start_matches("### ").to_string();
        } else if !line.is_empty() && !current_field.is_empty() {
            if let Some(ref mut chapter) = current_chapter {
                match current_field.as_str() {
                    "簡略" => {
                        if !chapter.simple_description.is_empty() {
                            chapter.simple_description.push('\n');
                        }
                        chapter.simple_description.push_str(line);
                    },
                    "詳細" => {
                        if !chapter.detailed_description.is_empty() {
                            chapter.detailed_description.push('\n');
                        }
                        chapter.detailed_description.push_str(line);
                    },
                    _ => {},
                }
            }
        }

        i += 1;
    }

    // 最後のチャプターを保存
    if let Some(chapter) = current_chapter.take() {
        project.chapters.push(chapter);
    }

    Ok(i)
}

/// スクリプトラインをパース
fn parse_script_lines(lines: &[&str], start: usize, project: &mut ProjectData) -> Result<usize> {
    let mut i = start;

    while i < lines.len() {
        let line = lines[i].trim();

        // 次のセクションに到達したら終了
        if line.starts_with("# ") {
            break;
        }

        // チャプターヘッダー (## チャプター名)
        if line.starts_with("## ") {
            let chapter_name = line.trim_start_matches("## ");
            // チャプターが存在しない場合は自動生成
            if let Some(chapter) = project.chapters.chapters.iter().find(|c| c.title == chapter_name) {
                project.lines.push(ScriptLine::new_chapter(&chapter.id));
            } else {
                // チャプターがない場合は自動作成
                let new_chapter = Chapter::new(chapter_name.to_string());
                let chapter_id = new_chapter.id;
                project.chapters.push(new_chapter);
                project.lines.push(ScriptLine::new_chapter(&chapter_id));
            }
        } else if !line.is_empty() {
            // スクリプトラインをパース
            if let Some(script_line) = parse_single_script_line(line, project)? {
                project.lines.push(script_line);
            }
        }

        i += 1;
    }

    Ok(i)
}

/// 単一のスクリプトラインをパース
fn parse_single_script_line(line: &str, project: &mut ProjectData) -> Result<Option<ScriptLine>> {
    // [キャラクター名] セリフ または [チャプター名] のフォーマットをパース
    if line.starts_with("[") && line.contains("]") {
        let end_bracket = line.find("]").unwrap();
        let name = &line[1..end_bracket];
        let rest = line[end_bracket + 1..].trim();

        // チャプターかキャラクターか判定
        if let Some(chapter) = project.chapters.chapters.iter().find(|c| c.title == name) {
            // チャプター行
            return Ok(Some(ScriptLine::new_chapter(&chapter.id)));
        } else if let Some(character) = project.characters.characters.iter().find(|c| c.name == name) {
            // ダイアログ行
            return Ok(Some(ScriptLine::new_dialogue(character.id, rest)));
        } else {
            // キャラクターもチャプターも見つからない場合は警告してスキップ
            eprintln!("Warning: Unknown character or chapter: {}", name);
            return Ok(None);
        }
    }

    // 特殊フォーマットをまず最初にチェック
    if line.starts_with("ナレーション:") || line.starts_with("ナレーション：") || line.starts_with("N:") || line.starts_with("N：") {
        // ナレーション //
        let text = line.trim_start_matches("ナレーション:").trim_start_matches("ナレーション：")
            .trim_start_matches("N:").trim_start_matches("N：").trim().to_string();
        return Ok(Some(ScriptLine::new_stage(true, &text)));
    } else if line.starts_with("ト書き:") || line.starts_with("ト書き：") || line.starts_with("SD:") || line.starts_with("SD：") {
        // ト書き //
        let text = line.trim_start_matches("ト書き:").trim_start_matches("ト書き：")
            .trim_start_matches("SD:").trim_start_matches("SD：").trim().to_string();
        return Ok(Some(ScriptLine::new_stage(false, &text)));
    } else if line.starts_with("BGM:") || line.starts_with("BGM：") {
        // BGM（マークダウン形式: [description](file_path)）
        let content = line.trim_start_matches("BGM:").trim_start_matches("BGM：").trim();
        if let Some(script_line) = parse_markdown_sound(content, true)? {
            return Ok(Some(script_line));
        }
        return Ok(None);
    } else if line.starts_with("SE:") || line.starts_with("SE：") {
        // SE（マークダウン形式: [description](file_path)）
        let content = line.trim_start_matches("SE:").trim_start_matches("SE：").trim();
        if let Some(script_line) = parse_markdown_sound(content, false)? {
            return Ok(Some(script_line));
        }
        return Ok(None);
    }

    // キャラクター名:セリフ または キャラクター名：セリフ のフォーマット
    if line.contains(':') || line.contains('：') {
        // ':' または '：' で分割
        let parts: Vec<&str> = if line.contains(':') {
            line.splitn(2, ':').collect()
        } else {
            line.splitn(2, '：').collect()
        };

        if parts.len() == 2 {
            let name = parts[0].trim();
            let text = parts[1].trim();

            // チャプターかキャラクターか判定
            if let Some(chapter) = project.chapters.chapters.iter().find(|c| c.title == name) {
                // チャプター行（テキストなし）
                return Ok(Some(ScriptLine::new_chapter(&chapter.id)));
            } else if let Some(character) = project.characters.characters.iter().find(|c| c.name == name) {
                // ダイアログ行
                return Ok(Some(ScriptLine::new_dialogue(character.id, text)));
            } else {
                // キャラクターが見つからない場合は自動作成
                let new_character = Character::new(name.to_string());
                let character_id = new_character.id;
                project.characters.push(new_character);
                return Ok(Some(ScriptLine::new_dialogue(character_id, text)));
            }
        }
    }

    Ok(None)
}

/// マークダウン形式 [description](file_path) をパース
fn parse_markdown_sound(content: &str, is_bgm: bool) -> Result<Option<ScriptLine>> {
    // [description](file_path) の形式をパース
    if !content.contains('[') || !content.contains(']') || !content.contains('(') || !content.contains(')') {
        return Ok(None);
    }

    let bracket_start = content.find('[');
    let bracket_end = content.find(']');
    let paren_start = content.find('(');
    let paren_end = content.rfind(')');

    if let (Some(bs), Some(be), Some(ps), Some(pe)) = (bracket_start, bracket_end, paren_start, paren_end) {
        if bs < be && be < ps && ps < pe {
            let description = content[bs + 1..be].to_string();
            let file_path = content[ps + 1..pe].to_string();

            return Ok(Some(ScriptLine::new_sound(
                is_bgm,
                PathBuf::from(file_path),
                &description,
            )));
        }
    }

    Ok(None)
}
