use std::slice::Iter;
use std::path::PathBuf;
use undo::{Edit, Record};
use uuid::Uuid;
use anyhow::Result;
use crate::about::FILE_VERSION;
use crate::core::{save,load};
use crate::model::{Chapter, Chapters, Character, Characters, KindScriptLine, Lines, Scenario, ScriptLine};
/// # プロジェクトの状態管理
#[derive(Debug)]
pub struct ProjectState {
    pub data: ProjectData,
    pub record: Record<ProjectEdit>,
}
#[derive(Debug)]
pub struct ProjectData {
    pub version: &'static str,
    pub font_path: Option<PathBuf>,
    pub scenario: Scenario,
    pub lines: Lines,
    pub characters: Characters,
    pub chapters: Chapters,
}
impl ProjectData {
    pub fn new() -> Self {
        ProjectData {
            version: FILE_VERSION,
            font_path: None,
            scenario: Scenario::new("無題のファイル".to_string()),
            lines: Lines::new(),
        characters: Characters::new(),
            chapters: Chapters::new(),
        }
    }
    pub fn get_character_by_id(&self, id:Uuid) -> Option<Character> {
        self.characters.characters.iter().find(|c| c.id == id).cloned()
    }
    pub fn get_id_by_character(&self, name: &str) -> Option<Uuid> {
        self.characters.characters.iter().find(|c| c.name == name).map(|c| c.id)
    }
    pub fn get_id_by_chapter(&self, title: &str) -> Option<Uuid> {
        self.chapters.chapters.iter().find(|c| c.title == title).map(|c| c.id)
    }
    pub fn get_chapter_by_id(&self, id:Uuid) -> Option<Chapter> {
        self.chapters.chapters.iter().find(|c| c.id == id).cloned()
    }
    pub fn get_name_by_index(&self, index: usize) -> Option<String> {
        match self.lines.lines[index].mine_type() {
            KindScriptLine::Chapter => {
                let chapter_id = self.lines.lines[index].get_id();
                if let Some(chapter) = self.get_chapter_by_id(chapter_id) {
                    return Some(chapter.title.clone());
                } else {
                    return None;
                }
            },
            KindScriptLine::Dialogue => {
                let character_id = self.lines.lines[index].get_id();
                if let Some(character) = self.get_character_by_id(character_id){
                    return Some(character.name.clone());
                } else {
                    return None;
                }
            },
            _ => return None,
        }
    }
}
#[derive(Debug)]
pub enum ProjectEdit {
    // ScriptLine //
    EditScriptLineID { index: usize, new_id: Uuid },
    EditScriptLineContent { index: usize, new_content: String },
    EditScriptLinePathbuf { index: usize, new_pathbuf: std::path::PathBuf },
    // Lines //
    AddLine(ScriptLine),
    RemoveLine { index: usize, line: Option<ScriptLine> },
    MoveLine { from_index: usize, to_index: usize },
    // Scenario //
    EditScenarioTitle(String),
    EditScenarioAuthor(String),
    EditScenarioSimpleDescription(String),
    EditScenarioDetailedDescription(String),
    // Character //
    AddCharacter(Character),
    RemoveCharacter { index: usize, character: Option<Character>, removed_lines: Vec<(usize, ScriptLine)> },
    EditCharacterName { id:Uuid, new_name: String },
    EditCharacterActor { id:Uuid, new_actor:String },
    EditCharacterSimpleDescription { id:Uuid, new_simple_description:String },
    EditCharacterDetailedDescription { id:Uuid, new_detailed_description:String },
    // Chapter //
    AddChapter(Chapter),
    RemoveChapter { index: usize, chapter: Option<Chapter>, removed_lines: Vec<(usize, ScriptLine)> },
    EditChapterTitle { id: Uuid, new_title: String },
    EditChapterSimpleDescription { id: Uuid, new_simple_description: String },
    EditChapterDetailedDescription { id: Uuid, new_detailed_description: String },
}
impl Edit for ProjectEdit {
    type Target = ProjectData;
    type Output = ();
    fn edit(&mut self, target: &mut ProjectData) {
        match self {
            // ScriptLine //
            ProjectEdit::EditScriptLineID { index, new_id } => {
                if *index < target.lines.lines.len() {
                    let old_id = target.lines.lines[*index].get_id();
                    target.lines.lines[*index].edit_id(*new_id);
                    *new_id = old_id;
                }
            },
            ProjectEdit::EditScriptLineContent { index, new_content } => {
                if *index < target.lines.lines.len() {
                    let old_content = target.lines.lines[*index].get_content();
                    target.lines.lines[*index].edit_content(new_content.clone());
                    *new_content = old_content;
                }
            },
            ProjectEdit::EditScriptLinePathbuf { index, new_pathbuf } => {
                if *index < target.lines.lines.len() {
                    let old_pathbuf = target.lines.lines[*index].get_pathbuf();
                    target.lines.lines[*index].edit_pathbuf(new_pathbuf.clone());
                    *new_pathbuf = old_pathbuf;
                }
            },
            // Line //
            ProjectEdit::AddLine(line) => {
                // 登場人物の登場回数を更新する
                if line.mine_type() == KindScriptLine::Dialogue {
                    if let Some(character) = target.characters.characters.iter_mut().find(|c| c.id == line.get_id()) {
                        character.countup();
                    }
                }
                target.lines.push(line.clone());
            },
            ProjectEdit::RemoveLine { index, line } => {
                if *index < target.lines.lines.len() {
                    let removed = target.lines.remove(*index);
                    if removed.mine_type() == KindScriptLine::Dialogue {
                        if let Some(character) = target.characters.characters.iter_mut().find(|c| c.id == removed.get_id()) {
                            character.countdown();
                        }
                    }
                    *line = Some(removed);
                }
            },
            ProjectEdit::MoveLine { from_index, to_index } => {
                target.lines.shift(*from_index, *to_index);
            },
            // Scenario //
            ProjectEdit::EditScenarioTitle(new_title) => {
                let old_title = target.scenario.title.clone();
                target.scenario.title = new_title.clone();
                *new_title = old_title;
            },
            ProjectEdit::EditScenarioAuthor(new_author) => {
                let old_author = target.scenario.author.clone();
                target.scenario.author = new_author.clone();
                *new_author = old_author;
            },
            ProjectEdit::EditScenarioSimpleDescription(new_simple_description) => {
                let old_simple_description = target.scenario.simple_description.clone();
                target.scenario.simple_description = new_simple_description.clone();
                *new_simple_description = old_simple_description;
            },
            ProjectEdit::EditScenarioDetailedDescription(new_detailed_description) => {
                let old_detailed_description = target.scenario.detailed_description.clone();
                target.scenario.detailed_description = new_detailed_description.clone();
                *new_detailed_description = old_detailed_description;
            },
            // Character //
            ProjectEdit::AddCharacter(character) => {
                target.characters.push(character.clone());
            },
            ProjectEdit::RemoveCharacter { index, character, removed_lines } => {
                if *index < target.characters.characters.len() {
                    let removed = target.characters.characters.remove(*index);
                    removed_lines.clear();
                    for line_index in (0..target.lines.lines.len()).rev() {
                        let line = &target.lines.lines[line_index];
                        if line.mine_type() == KindScriptLine::Dialogue && line.get_id() == removed.id {
                            let removed_line = target.lines.remove(line_index);
                            removed_lines.push((line_index, removed_line));
                        }
                    }
                    removed_lines.reverse();
                    *character = Some(removed);
                }
            },
            ProjectEdit::EditCharacterName { id, new_name } => {
                if let Some(character) = target.characters.characters.iter_mut().find(|c| c.id == *id) {
                    let old_name = character.name.clone();
                    character.name = new_name.clone();
                    *new_name = old_name;
                }
            },
            ProjectEdit::EditCharacterActor { id, new_actor } => {
                if let Some(character) = target.characters.characters.iter_mut().find(|c| c.id == *id) {
                    let old_actor = character.actor.clone();
                    character.actor = new_actor.clone();
                    *new_actor = old_actor;
                }
            },
            ProjectEdit::EditCharacterSimpleDescription { id, new_simple_description } => {
                if let Some(character) = target.characters.characters.iter_mut().find(|c| c.id == *id) {
                    let old_simple_description = character.simple_description.clone();
                    character.simple_description = new_simple_description.clone();
                    *new_simple_description = old_simple_description;
                }
            },
            ProjectEdit::EditCharacterDetailedDescription { id, new_detailed_description } => {
                if let Some(character) = target.characters.characters.iter_mut().find(|c| c.id == *id) {
                    let old_detailed_description = character.detailed_description.clone();
                    character.detailed_description = new_detailed_description.clone();
                    *new_detailed_description = old_detailed_description;
                }
            },
            // Chapter //
            ProjectEdit::AddChapter(chapter) => {
                target.chapters.push(chapter.clone());
            },
            ProjectEdit::RemoveChapter { index, chapter, removed_lines } => {
                if *index < target.chapters.chapters.len() {
                    let removed = target.chapters.chapters.remove(*index);
                    removed_lines.clear();
                    for line_index in (0..target.lines.lines.len()).rev() {
                        let line = &target.lines.lines[line_index];
                        if line.mine_type() == KindScriptLine::Chapter && line.get_id() == removed.id {
                            let removed_line = target.lines.remove(line_index);
                            removed_lines.push((line_index, removed_line));
                        }
                    }
                    removed_lines.reverse();
                    *chapter = Some(removed);
                }
            },
            ProjectEdit::EditChapterTitle { id, new_title } => {
                if let Some(chapter) = target.chapters.chapters.iter_mut().find(|c| c.id == *id) {
                    let old_title = chapter.title.clone();
                    chapter.title = new_title.clone();
                    *new_title = old_title;
                }
            },
            ProjectEdit::EditChapterSimpleDescription { id, new_simple_description } => {
                if let Some(chapter) = target.chapters.chapters.iter_mut().find(|c| c.id == *id) {
                    let old_simple_description = chapter.simple_description.clone();
                    chapter.simple_description = new_simple_description.clone();
                    *new_simple_description = old_simple_description;
                }
            },
            ProjectEdit::EditChapterDetailedDescription { id, new_detailed_description } => {
                if let Some(chapter) = target.chapters.chapters.iter_mut().find(|c| c.id == *id) {
                    let old_detailed_description = chapter.detailed_description.clone();
                    chapter.detailed_description = new_detailed_description.clone();
                    *new_detailed_description = old_detailed_description;
                }
            },
        }
    }
    fn undo(&mut self, target: &mut ProjectData) {
        match self {
            // ScriptLine //
            ProjectEdit::EditScriptLineID { index, new_id } => {
                if *index < target.lines.lines.len() {
                    let old_id = target.lines.lines[*index].get_id();
                    target.lines.lines[*index].edit_id(*new_id);
                    *new_id = old_id;
                }
            },
            ProjectEdit::EditScriptLineContent { index, new_content } => {
                if *index < target.lines.lines.len() {
                    let old_content = target.lines.lines[*index].get_content();
                    target.lines.lines[*index].edit_content(new_content.clone());
                    *new_content = old_content;
                }
            },
            ProjectEdit::EditScriptLinePathbuf { index, new_pathbuf } => {
                if *index < target.lines.lines.len() {
                    let old_pathbuf = target.lines.lines[*index].get_pathbuf();
                    target.lines.lines[*index].edit_pathbuf(new_pathbuf.clone());
                    *new_pathbuf = old_pathbuf;
                }
            },
            // Lines //
            ProjectEdit::AddLine(line) => {
                if line.mine_type() == KindScriptLine::Dialogue {
                    if let Some(character) = target.characters.characters.iter_mut().find(|c| c.id == line.get_id()) {
                        character.countdown();
                    }
                }
                target.lines.pop();
            },
            ProjectEdit::RemoveLine { index, line } => {
                if let Some(removed_line) = line.take() {
                    if removed_line.mine_type() == KindScriptLine::Dialogue {
                        if let Some(character) = target.characters.characters.iter_mut().find(|c| c.id == removed_line.get_id()) {
                            character.countup();
                        }
                    }
                    target.lines.insert(*index, removed_line);
                }
            },
            ProjectEdit::MoveLine { from_index, to_index } => {
                target.lines.shift(*to_index, *from_index);
            },
            // Scenario //
            ProjectEdit::EditScenarioTitle(old_title) => {
                let new_title = target.scenario.title.clone();
                target.scenario.title = old_title.clone();
                *old_title = new_title;
            },
            ProjectEdit::EditScenarioAuthor(old_author) => {
                let new_author = target.scenario.author.clone();
                target.scenario.author = old_author.clone();
                *old_author = new_author;
            },
            ProjectEdit::EditScenarioSimpleDescription(old_simple_description) => {
                let new_simple_description = target.scenario.simple_description.clone();
                target.scenario.simple_description = old_simple_description.clone();
                *old_simple_description = new_simple_description;
            },
            ProjectEdit::EditScenarioDetailedDescription(old_detailed_description) => {
                let new_detailed_description = target.scenario.detailed_description.clone();
                target.scenario.detailed_description = old_detailed_description.clone();
                *old_detailed_description = new_detailed_description;
            },
            // Character //
            ProjectEdit::AddCharacter(character) => {
                target.characters.remove(&character.id);
            },
            ProjectEdit::RemoveCharacter { index, character, removed_lines } => {
                if let Some(removed_character) = character.take() {
                    target.characters.characters.insert(*index, removed_character);
                    for (line_index, removed_line) in removed_lines.iter().cloned() {
                        target.lines.insert(line_index, removed_line);
                    }
                }
            },
            ProjectEdit::EditCharacterName { id, new_name } => {
                if let Some(character) = target.characters.characters.iter_mut().find(|c| c.id == *id) {
                    let old_name = character.name.clone();
                    character.name = new_name.clone();
                    *new_name = old_name;
                }
            },
            ProjectEdit::EditCharacterActor { id, new_actor } => {
                if let Some(character) = target.characters.characters.iter_mut().find(|c| c.id == *id) {
                    let old_actor = character.actor.clone();
                    character.actor = new_actor.clone();
                    *new_actor = old_actor;
                }
            },
            ProjectEdit::EditCharacterSimpleDescription { id, new_simple_description } => {
                if let Some(character) = target.characters.characters.iter_mut().find(|c| c.id == *id) {
                    let old_simple_description = character.simple_description.clone();
                    character.simple_description = new_simple_description.clone();
                    *new_simple_description = old_simple_description;
                }
            },
            ProjectEdit::EditCharacterDetailedDescription { id, new_detailed_description } => {
                if let Some(character) = target.characters.characters.iter_mut().find(|c| c.id == *id) {
                    let old_detailed_description = character.detailed_description.clone();
                    character.detailed_description = new_detailed_description.clone();
                    *new_detailed_description = old_detailed_description;
                }
            },
            // Chapter //
            ProjectEdit::AddChapter(chapter) => {
                target.chapters.remove(&chapter.id);
            },
            ProjectEdit::RemoveChapter { index, chapter, removed_lines } => {
                if let Some(removed_chapter) = chapter.take() {
                    target.chapters.insert(*index, removed_chapter);
                    for (line_index, removed_line) in removed_lines.iter().cloned() {
                        target.lines.insert(line_index, removed_line);
                    }
                }
            },
            ProjectEdit::EditChapterTitle { id, new_title } => {
                if let Some(chapter) = target.chapters.chapters.iter_mut().find(|c| c.id == *id) {
                    let old_title = chapter.title.clone();
                    chapter.title = new_title.clone();
                    *new_title = old_title;
                }
            },
            ProjectEdit::EditChapterSimpleDescription { id, new_simple_description } => {
                if let Some(chapter) = target.chapters.chapters.iter_mut().find(|c| c.id == *id) {
                    let old_simple_description = chapter.simple_description.clone();
                    chapter.simple_description = new_simple_description.clone();
                    *new_simple_description = old_simple_description;
                }
            },
            ProjectEdit::EditChapterDetailedDescription { id, new_detailed_description } => {
                if let Some(chapter) = target.chapters.chapters.iter_mut().find(|c| c.id == *id) {
                    let old_detailed_description = chapter.detailed_description.clone();
                    chapter.detailed_description = new_detailed_description.clone();
                    *new_detailed_description = old_detailed_description;
                }
            },
        }
    }
}
impl ProjectState {
    pub fn new() -> Self {
        Self {
            data: ProjectData::new(),
            record: Record::new(),
        }
    }
    /// # sample
    /// サンプルのプロジェクトデータを作成する
    /// ## Example
    /// ```rust
    /// let data_project = buriki_system::model::ProjectState::sample();
    /// println!("{:?}", data_project);
    /// ```
    pub fn sample() -> Self {
        let mut data_project = ProjectState::new();
        data_project.data.scenario = Scenario::sample();
        data_project.data.characters = Characters::sample();
        return data_project;
    }
    pub fn number_sample() -> Self {
        let mut data_project = ProjectState::new();
        data_project.data.scenario = Scenario::sample();
        data_project.data.characters = Characters::number_sample();
        let character_ids: Vec<Uuid> = data_project.iter_characters().map(|character| character.id).collect();
        for (index, character_id) in character_ids.iter().enumerate() {
            data_project.add_line(ScriptLine::new_dialogue(*character_id, &format!("{}", index + 1).as_str()));
        }
        return data_project;
    }
    //////////
    // Edit //
    //////////
    // ScriptLine //
    pub fn edit_script_line_id(&mut self, index: usize, new_id: Uuid) {
        self.record.edit(&mut self.data, ProjectEdit::EditScriptLineID { index, new_id });
    }
    pub fn edit_script_line_content(&mut self, index: usize, new_content: String) {
        self.record.edit(&mut self.data, ProjectEdit::EditScriptLineContent { index, new_content });
    }
    pub fn edit_script_line_pathbuf(&mut self, index: usize, new_pathbuf: std::path::PathBuf) {
        self.record.edit(&mut self.data, ProjectEdit::EditScriptLinePathbuf { index, new_pathbuf });
    }
    // Line //
    pub fn add_line(&mut self, line: ScriptLine) {
        self.record.edit(&mut self.data, ProjectEdit::AddLine(line));
    }
    pub fn remove_line(&mut self, index: usize) {
        self.record.edit(&mut self.data, ProjectEdit::RemoveLine { index, line: None });
    }
    pub fn move_line(&mut self, from_index: usize, to_index: usize) {
        self.record.edit(&mut self.data, ProjectEdit::MoveLine { from_index, to_index });
    }
    // Scenario //
    pub fn edit_scenario_title(&mut self, new_title: String) {
        self.record.edit(&mut self.data, ProjectEdit::EditScenarioTitle(new_title));
    }
    pub fn edit_scenario_author(&mut self, new_author: String) {
        self.record.edit(&mut self.data, ProjectEdit::EditScenarioAuthor(new_author));
    }
    pub fn edit_scenario_simple_description(&mut self, new_simple_description: String) {
        self.record.edit(&mut self.data, ProjectEdit::EditScenarioSimpleDescription(new_simple_description));
    }
    pub fn edit_scenario_detailed_description(&mut self, new_detailed_description: String) {
        self.record.edit(&mut self.data, ProjectEdit::EditScenarioDetailedDescription(new_detailed_description));
    }
    // Character //
    pub fn add_character(&mut self, character: Character) {
        if self.iter_characters().any(|c| c.name == character.name) {
            return;
        }
        self.record.edit(&mut self.data, ProjectEdit::AddCharacter(character));
    }
    pub fn remove_character(&mut self, id: Uuid) {
        if let Some(index) = self.data.characters.characters.iter().position(|c| c.id == id) {
            self.record.edit(&mut self.data, ProjectEdit::RemoveCharacter { index, character: None, removed_lines: Vec::new() });
        }
    }
    pub fn edit_character_name(&mut self,id:Uuid,new_name:String) {
        if self.data.characters.characters.iter().any(|c| c.name == new_name) {
            return;
        }
        self.record.edit(&mut self.data, ProjectEdit::EditCharacterName { id, new_name: new_name.clone() });
    }
    pub fn edit_character_actor(&mut self, id:Uuid, new_actor:String) {
        self.record.edit(&mut self.data, ProjectEdit::EditCharacterActor { id, new_actor: new_actor.clone() });
    }
    pub fn edit_character_simple_description(&mut self, id:Uuid, new_simple_description:String) {
        self.record.edit(&mut self.data, ProjectEdit::EditCharacterSimpleDescription { id, new_simple_description: new_simple_description.clone() });
    }
    pub fn edit_character_detailed_description(&mut self, id:Uuid, new_detailed_description:String) {
        self.record.edit(&mut self.data, ProjectEdit::EditCharacterDetailedDescription { id, new_detailed_description: new_detailed_description.clone() });
    }
    // Chapter //
    pub fn add_chapter(&mut self, chapter: Chapter) {
        if self.data.chapters.chapters.iter().any(|c| c.title == chapter.title) {
            return;
        }
        self.record.edit(&mut self.data, ProjectEdit::AddChapter(chapter));
    }
    pub fn remove_chapter(&mut self, id: Uuid) {
        if let Some(index) = self.data.chapters.chapters.iter().position(|c| c.id == id) {
            self.record.edit(&mut self.data, ProjectEdit::RemoveChapter { index, chapter: None, removed_lines: Vec::new() });
        }
    }
    pub fn edit_chapter_title(&mut self, id:Uuid, new_title:String) {
        if self.iter_chapters().any(|c| c.title == new_title) {
            return;
        }
        self.record.edit(&mut self.data, ProjectEdit::EditChapterTitle { id, new_title: new_title.clone() });
    }
    pub fn edit_chapter_simple_description(&mut self, id:Uuid, new_simple_description:String) {
        self.record.edit(&mut self.data, ProjectEdit::EditChapterSimpleDescription { id, new_simple_description: new_simple_description.clone() });
    }
    pub fn edit_chapter_detailed_description(&mut self, id:Uuid, new_detailed_description:String) {
        self.record.edit(&mut self.data, ProjectEdit::EditChapterDetailedDescription { id, new_detailed_description: new_detailed_description.clone() });
    }
    ///////////////
    // Undo/Redo //
    ///////////////
    pub fn undo(&mut self) {
        if self.record.can_undo() {
            self.record.undo(&mut self.data);
        }
    }
    pub fn redo(&mut self) {
        if self.record.can_redo() {
            self.record.redo(&mut self.data);
        }
    }
    //////////
    // Iter //
    //////////
    /// charactersのイテレータを取得する
    /// ## Example
    /// ```rust
    /// let data_project = buriki_system::model::ProjectState::sample();
    /// for character in data_project.iter_characters() {
    ///     println!("{:?}", character);
    /// }
    /// ```
    pub fn iter_characters(&self) -> Iter<'_, Character> {
        self.data.characters.characters.iter()
    }
    /// linesのイテレータを取得する
    /// ## Example
    /// ```rust
    /// let data_project = buriki_system::model::ProjectState::sample();
    /// for line in data_project.iter_lines() {
    ///     println!("{:?}", line);
    /// }
    /// ```
    pub fn iter_lines(&self) -> Iter<'_, ScriptLine> {
        self.data.lines.lines.iter()
    }
    /// chaptersのイテレータを取得する
    /// ## Example
    /// ```rust
    /// let data_project = buriki_system::model::ProjectState::sample();
    /// for chapter in data_project.iter_chapters() {
    ///     println!("{:?}", chapter);
    /// }
    /// ```
    pub fn iter_chapters(&self) -> Iter<'_, Chapter> {
        self.data.chapters.chapters.iter()
    }
    /////////
    // Get //
    /////////
    // Get //
    /////////
    /// キャラクター名からIDを取得する
    pub fn get_id_by_character(&self, name: &str) -> Option<Uuid> {
        self.data.get_id_by_character(name)
    }
    /// IDからCharacterを取得する
    pub fn get_character_by_id(&self, id:Uuid) -> Option<Character> {
        self.data.get_character_by_id(id)
    }
    /// チャプター名からIDを取得する
    pub fn get_id_by_chapter(&self, title: &str) -> Option<Uuid> {
        self.data.get_id_by_chapter(title)
    }
    /// IDからChapterを取得する
    pub fn get_chapter_by_id(&self, id:Uuid) -> Option<Chapter> {
        self.data.get_chapter_by_id(id)
    }
    /////////
    // 機能 //
    /////////
    /// 新規プロジェクトを作成する
    pub fn new_project(&mut self) {
        self.data = ProjectData::new();
        self.record.clear();
    }
    /// プロジェクトを保存する
    pub fn save_project(&mut self, path: PathBuf) -> Result<()> {
        match save(&self.data, path.to_str().unwrap()){
            Ok(_) => {
                self.record.set_saved();
                Ok(())
            },
            Err(e) => Err(e),
        }
    }
    /// プロジェクトを読み込む
    pub fn load_project(&mut self, path: PathBuf) -> Result<()> {
        match load(path.to_str().unwrap()) {
            Ok(loaded_data) => {
                self.data = loaded_data;
                self.record.clear();
                Ok(())
            },
            Err(e) => Err(e),
        }
    }
    ////////////////
    // 状態情報確認 //
    ////////////////
    pub fn script_line_type(&self, index:usize) -> KindScriptLine {
        self.data.lines.lines[index].mine_type()
    }
    pub fn lines_len(&self) -> usize {
        self.data.lines.lines.len()
    }
    pub fn characters_len(&self) -> usize {
        self.data.characters.characters.len()
    }
    pub fn limit(&self) -> usize {
        self.record.limit()
    }
    pub fn is_saved(&self) -> bool {
        self.record.is_saved()
    }
}