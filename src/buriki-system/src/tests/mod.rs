pub mod creat;
pub mod save;
pub mod load;
pub mod save_load;

use std::path::PathBuf;
use crate::model::ProjectData;
use crate::model::ScriptLine;
pub fn create_example_data() -> ProjectData {
    let mut project = ProjectData::new();
    project.scenario.title = "脚本名".to_string();
    project.scenario.author = "脚本者を入力する".to_string();
    project.scenario.simple_description = "シナリオの簡略的な説明を入力する\n複数行の説明も改行して入力できる".to_string();
    project.scenario.detailed_description = "シナリオの詳細的な説明を入力する\n複数行の説明も改行して入力できる".to_string();
    project.characters.add_character("ブリキ");
    project.characters.characters[0].actor = "役者名を入力する".to_string();
    project.characters.characters[0].simple_description = "登場人物の簡略的な説明を入力する".to_string();
    project.characters.characters[0].detailed_description = "登場人物の詳細的な説明を入力する".to_string();
    project.characters.add_character("アクター");
    project.characters.add_character("人形師");
    project.chapters.add_chapter("序");
    project.chapters.chapters[0].simple_description = "チャプターの簡略的な説明を入力する".to_string();
    project.chapters.chapters[0].detailed_description = "チャプターの詳細的な説明を入力する".to_string();
    project.chapters.add_chapter("破");
    project.chapters.add_chapter("急");
    project.lines.push(ScriptLine::new_chapter(&project.chapters.chapters[0].id));
    project.lines.push(ScriptLine::new_dialogue(project.characters.characters[0].id, "セリフはコロン区切りで入力されます"));
    project.lines.push(ScriptLine::new_dialogue(project.characters.characters[1].id, "セリフはコロン区切りで入力されます"));
    project.lines.push(ScriptLine::new_chapter(&project.chapters.chapters[1].id));
    project.lines.push(ScriptLine::new_stage(true, "ナレーションは「ナレーション」か「N」で入力されます"));
    project.lines.push(ScriptLine::new_stage(false, "ト書きは「ト書き」か「SD」で入力されます"));
    project.lines.push(ScriptLine::new_sound(true, PathBuf::from("sound.mp3"), "「BGM」でBGMを入力できます"));
    project.lines.push(ScriptLine::new_sound(false, PathBuf::from("sound.mp3"), "「SE」で効果音を入力できます"));
    project.lines.push(ScriptLine::new_chapter(&project.chapters.chapters[2].id));
    project.lines.push(ScriptLine::new_dialogue(project.characters.characters[2].id, "チャプターがデータにない場合、自動的に追加されます。"));
    project.lines.push(ScriptLine::new_dialogue(project.characters.characters[2].id, "人物がデータにない場合、自動的に追加されます。"));
    return project;
}