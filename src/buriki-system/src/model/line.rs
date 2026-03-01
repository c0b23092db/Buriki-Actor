/// 台本全体を表す構造体

use std::path::PathBuf;
use uuid::Uuid;

/// # KindScriptLine
/// 行の種類を表す列挙型
/// - Dialogue: 台詞行
/// - Narration: ナレーション行
/// - StageDirection: ト書き行
/// - Bgm: BGM行
/// - SE: SE行
/// - Chapter: 章行
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KindScriptLine {
    /// None
    None = 0,
    /// 台詞行
    Dialogue = 1,
    /// ナレーション行
    Narration,
    /// ト書き行
    StageDirection,
    /// 章行
    Chapter,
    /// BGM行
    Bgm,
    /// SE行
    Se,
}
impl std::fmt::Display for KindScriptLine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let label = match self {
            KindScriptLine::None => "KindScriptLine::None",
            KindScriptLine::Dialogue => "KindScriptLine::Dialogue",
            KindScriptLine::Narration => "KindScriptLine::Narration",
            KindScriptLine::StageDirection => "KindScriptLine::StageDirection",
            KindScriptLine::Bgm => "KindScriptLine::Bgm",
            KindScriptLine::Se => "KindScriptLine::Se",
            KindScriptLine::Chapter => "KindScriptLine::Chapter",
        };
        write!(f, "{label}")
    }
}
#[derive(Debug,Clone,PartialEq)]
pub struct Lines {
    pub lines: Vec<ScriptLine>,
    pub count: usize,
}
impl Lines {
    pub fn new() -> Self {
        Self {
            lines: Vec::new(),
            count: 0,
        }
    }
    /// Linesに行を追加する
    /// ## Example
    /// ```rust
    /// use buriki_system::model::{Lines, ScriptLine, KindScriptLine, Characters};
    /// let mut lines = Lines::new();
    /// let mut characters = Characters::new();
    /// characters.add_character("A");
    /// characters.add_character("B");
    /// lines.push(ScriptLine::new_dialogue(characters.characters[0].id, "A"));
    /// lines.push(ScriptLine::new_dialogue(characters.characters[1].id, "B"));
    /// assert_eq!(lines.count, 2);
    /// ```
    pub fn push(&mut self, line: ScriptLine) {
        self.count += 1;
        self.lines.push(line);
    }
    /// 指定した位置に行を挿入する
     /// ## Example
     /// ```rust
    /// use buriki_system::model::{Lines, ScriptLine, KindScriptLine, Characters};
    /// let mut lines = Lines::new();
    /// let mut characters = Characters::new();
    /// characters.add_character("A");
    /// characters.add_character("B");
    /// characters.add_character("C");
    /// lines.push(ScriptLine::new_dialogue(characters.characters[0].id, "A"));
    /// lines.push(ScriptLine::new_dialogue(characters.characters[1].id, "B"));
    /// lines.insert(1, ScriptLine::new_dialogue(characters.characters[2].id, "C"));
    /// assert_eq!(lines.lines[1].get_id(), characters.characters[2].id);
     /// ```
    pub fn insert(&mut self, index: usize, line: ScriptLine) {
        self.count += 1;
        self.lines.insert(index, line);
    }
    /// 最後の行を削除する
    /// ## Example
    /// ```rust
    /// use buriki_system::model::{Lines, ScriptLine, KindScriptLine, Characters};
    /// let mut lines = Lines::new();
    /// let mut characters = Characters::new();
    /// characters.add_character("A");
    /// characters.add_character("B");
    /// lines.push(ScriptLine::new_dialogue(characters.characters[0].id, "A"));
    /// lines.push(ScriptLine::new_dialogue(characters.characters[1].id, "B"));
    /// lines.pop();
    /// assert_eq!(lines.lines[0].get_id(), characters.characters[0].id);
    /// ```
    pub fn pop(&mut self) -> ScriptLine {
        self.count -= 1;
        return self.lines.pop().unwrap_or(ScriptLine::None);
    }
    /// 指定した行を削除する
    /// ## Example
    /// ```rust
    /// use buriki_system::model::{Lines, ScriptLine, KindScriptLine, Characters};
    /// let mut lines = Lines::new();
    /// let mut characters = Characters::new();
    /// characters.add_character("A");
    /// characters.add_character("B");
    /// lines.push(ScriptLine::new_dialogue(characters.characters[0].id, "A"));
    /// lines.push(ScriptLine::new_dialogue(characters.characters[1].id, "B"));
    /// lines.remove(0);
    /// assert_eq!(lines.lines[0].get_id(), characters.characters[1].id);
    /// ```
    pub fn remove(&mut self, index: usize) -> ScriptLine {
        self.count -= 1;
        return self.lines.remove(index);
    }
    /// 指定した行を移動する
    /// ## Example
    /// ```rust
    /// use buriki_system::model::{Lines, ScriptLine, KindScriptLine, Characters};
    /// let mut lines = Lines::new();
    /// let mut characters = Characters::new();
    /// characters.add_character("A");
    /// characters.add_character("B");
    /// characters.add_character("C");
    /// lines.push(ScriptLine::new_dialogue(characters.characters[0].id, "A"));
    /// lines.push(ScriptLine::new_dialogue(characters.characters[1].id, "B"));
    /// lines.push(ScriptLine::new_dialogue(characters.characters[2].id, "C"));
    /// lines.shift(0, 2);
    /// assert_eq!(lines.lines[2].get_id(), characters.characters[0].id);
    /// ```
    pub fn shift(&mut self, from: usize, to: usize) {
        if from < self.lines.len() && to < self.lines.len() {
            let line = self.lines.remove(from);
            self.lines.insert(to, line);
        }
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }
}

/// # キャラクターの位置
/// - None: 位置なし
/// - Front: 正面
/// - Back: 背面
/// - Left: 左側
/// - Right: 右側
#[derive(Debug,Clone,PartialEq)]
enum ActorPosition {
    None,
    Front,
    Back,
    Left,
    Right,
}
/// # キャラクターとの距離
/// - None: 距離なし
/// - Far: 遠い
/// - Middlem: 中間
/// - Near: 近い
/// - Ear: 耳元
#[derive(Debug,Clone,PartialEq)]
enum ActorDistance{
    None,
    Far,
    Middlem,
    Near,
    Ear,
}
/// # 台詞行
#[derive(Debug, Clone, PartialEq)]
pub struct DialogueLine {
    pub id: Uuid,
    pub text: String,
    pub position: ActorPosition,
    pub distance: ActorDistance,
}
/// # ナレーション行
#[derive(Debug, Clone, PartialEq)]
pub struct NarrationLine {
    pub text: String,
}
/// # ト書き行
#[derive(Debug, Clone, PartialEq)]
pub struct StageDirectionLine {
    pub text: String,
}
/// # BGM行
#[derive(Debug, Clone, PartialEq)]
pub struct BgmLine {
    pub file_path: PathBuf,
    pub description: String,
}
/// # SE行
#[derive(Debug, Clone, PartialEq)]
pub struct SeLine {
    pub file_path: PathBuf,
    pub description: String,
}
/// # 章行
#[derive(Debug, Clone, PartialEq)]
pub struct ChapterLine {
    pub id: Uuid,
}
/// 台本の一行を表す列挙型
#[derive(Debug, Clone, PartialEq)]
pub enum ScriptLine {
    None,
    Dialogue(DialogueLine),
    Narration(NarrationLine),
    StageDirection(StageDirectionLine),
    Bgm(BgmLine),
    Se(SeLine),
    Chapter(ChapterLine),
}
impl ScriptLine{
    /// KindScriptLine::Dialogueの行を作成する
    pub fn new_dialogue(id:Uuid, text:&str) -> Self {
        ScriptLine::Dialogue(DialogueLine {
            id,
            text:text.to_owned(),
            position:ActorPosition::None,
            distance:ActorDistance::None,
        })
    }
    /// KindScriptLine::Narration,KindScriptLine::StageDirectionの行を作成する
    /// narrationがtrueならナレーション行、falseならト書き行を作成する
    pub fn new_stage(narration: bool, content: &str) -> Self {
        if narration {
            ScriptLine::Narration(NarrationLine {
                text: content.to_owned(),
            })
        } else {
            ScriptLine::StageDirection(StageDirectionLine {
                text: content.to_owned(),
            })
        }
    }
    /// KindScriptLine::Chapterの行を作成する
    pub fn new_chapter(id:&Uuid) -> Self {
        ScriptLine::Chapter(ChapterLine {
            id:*id,
        })
    }
    /// KindScriptLine::Bgm,KindScriptLine::Seの行を作成する
    /// bgmがtrueならBGM行、falseならSE行を作成する
    pub fn new_sound(bgm:bool, file_path:PathBuf, description: &str) -> Self {
        if bgm {
            ScriptLine::Bgm(BgmLine {
                file_path,
                description: description.to_owned(),
            })
        } else {
            ScriptLine::Se(SeLine {
                file_path,
                description: description.to_owned(),
            })
        }
    }
    /// ScriptLine::Noneを作成する
    pub fn none() -> Self {
        ScriptLine::None
    }
    /// 行の種類を取得する
    pub fn mine_type(&self) -> KindScriptLine {
        match self {
            ScriptLine::Dialogue(_) => KindScriptLine::Dialogue,
            ScriptLine::Narration(_) => KindScriptLine::Narration,
            ScriptLine::StageDirection(_) => KindScriptLine::StageDirection,
            ScriptLine::Chapter(_) => KindScriptLine::Chapter,
            ScriptLine::Bgm(_) => KindScriptLine::Bgm,
            ScriptLine::Se(_) => KindScriptLine::Se,
            _ => KindScriptLine::None,
        }
    }
    /// 行のIDをUuidで編集する
    pub fn edit_id(&mut self, new_id: Uuid) {
        match self {
            ScriptLine::Dialogue(line) => line.id = new_id,
            ScriptLine::Chapter(line) => line.id = new_id,
            _ => {},
        }
    }
    /// 行の内容や説明を編集する
    pub fn edit_content(&mut self, new_content: String) {
        match self {
            ScriptLine::Dialogue(line) => line.text = new_content,
            ScriptLine::Narration(line) => line.text = new_content,
            ScriptLine::StageDirection(line) => line.text = new_content,
            ScriptLine::Bgm(line) => line.description = new_content,
            ScriptLine::Se(line) => line.description = new_content,
            _ => {},
        }
    }
    /// PathBuf形式で編集する
    pub fn edit_pathbuf(&mut self, new_path: PathBuf) {
        match self {
            ScriptLine::Bgm(line) => line.file_path = new_path,
            ScriptLine::Se(line) => line.file_path = new_path,
            _ => {},
        }
    }
    /// 行のIDをUuidで取得する
    /// ## 注意
    /// DialogueLineとChapterLineのみIDを持つため、他の行種の場合は"00000000-0000-0000-0000-000000000000"を返す
    pub fn get_id(&self) -> Uuid {
        match self {
            ScriptLine::Dialogue(line) => line.id,
            ScriptLine::Chapter(line) => line.id,
            _ => Uuid::nil(),
        }
    }
    /// 行の内容や説明をStringで取得する
    pub fn get_content(&self) -> String {
        match self {
            ScriptLine::Dialogue(line) => line.text.clone(),
            ScriptLine::Narration(line) => line.text.clone(),
            ScriptLine::StageDirection(line) => line.text.clone(),
            ScriptLine::Bgm(line) => line.description.clone(),
            ScriptLine::Se(line) => line.description.clone(),
            ScriptLine::None => "None".to_string(),
            _ => "Error: get_content() by ScriptLine".to_string(),
        }
    }
    /// PathBuf形式で取得する
    pub fn get_pathbuf(&self) -> PathBuf {
        match self {
            ScriptLine::Bgm(line) => line.file_path.clone(),
            ScriptLine::Se(line) => line.file_path.clone(),
            _ => PathBuf::new(),
        }
    }
    /// CLI形式で行を取得する
    pub fn cli_format(self) -> String {
        match self {
            ScriptLine::Dialogue(line) => format!("台詞 - {}", line.text),
            ScriptLine::Narration(line) => format!("ナレーション - {}", line.text),
            ScriptLine::StageDirection(line) => format!("ト書き - {}", line.text),
            ScriptLine::Bgm(line) => format!("BGM: {} - {}", line.file_path.display(), line.description),
            ScriptLine::Se(line) => format!("SE: {} - {}", line.file_path.display(), line.description),
            ScriptLine::Chapter(line) => format!("章: {}", line.id),
            ScriptLine::None => "None".to_string(),
        }
    }
}
