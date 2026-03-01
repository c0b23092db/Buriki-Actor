use uuid::Uuid;
#[derive(Debug,Clone,PartialEq)]
pub struct Chapters {
    pub chapters: Vec<Chapter>,
    pub count: usize,
}
impl Chapters {
    pub fn new() -> Self {
        Self {
            chapters: Vec::new(),
            count: 0,
        }
    }
    /// Chapterを引数とし、同じ名前のチャプターがなければ追加
    /// ## Example
    /// ```rust
    /// let mut chapters = buriki_system::model::Chapters::new();
    /// chapters.add_chapter("A");
    /// chapters.add_chapter("A");
    /// assert_eq!(chapters.count, 1);
    /// ```
    pub fn add_chapter(&mut self, title: &str) -> bool {
        if !self.chapters.iter().any(|c| c.title == title) {
            self.chapters.push(Chapter::new(title.to_string()));
            self.count += 1;
            return true;
        }
        return false;
    }
    /// Charactersを引数とし、 同じ名前のチャプターがなければチャプターを追加
    /// ## Example
    /// ```rust
    /// use buriki_system::model::{Chapters,Chapter};
    /// let mut chapters = Chapters::new();
    /// chapters.push(Chapter::new("A".to_string()));
    /// chapters.push(Chapter::new("A".to_string()));
    /// assert_eq!(chapters.count, 1);
    /// ```
    pub fn push(&mut self,chapter:Chapter) -> bool {
        if !self.chapters.iter().any(|c| c.title == chapter.title) {
            self.chapters.push(chapter);
            self.count += 1;
            return true;
        }
        return false;
    }
    /// 指定した位置にチャプターを挿入する
    /// ## Example
    /// ```rust
    /// use buriki_system::model::{Chapters,Chapter};
    /// let mut chapters = Chapters::new();
    /// chapters.add_chapter("A");
    /// chapters.add_chapter("B");
    /// chapters.insert(1, Chapter::new("C".to_string()));
    /// chapters.insert(1, Chapter::new("C".to_string()));
    /// assert_eq!(chapters.count, 3);
    /// assert_eq!(chapters.chapters[1].title, "C".to_string());
    /// ```
    pub fn insert(&mut self, index: usize, chapter: Chapter) -> bool {
        if !self.chapters.iter().any(|c| c.title == chapter.title) {
            self.chapters.insert(index, chapter);
            self.count += 1;
            return true;
        }
        return false;
    }
    /// 指定したIDのチャプターを削除する
    /// ## Example
    /// ```rust
    /// use buriki_system::model::{Chapters,Chapter};
    /// let mut chapters = Chapters::new();
    /// chapters.add_chapter("A");
    /// chapters.add_chapter("B");
    /// let id = chapters.chapters[0].id;
    /// chapters.remove(&id);
    /// assert_eq!(chapters.chapters[0].title, "B".to_string());
    /// ```
    pub fn remove(&mut self, id:&Uuid) -> Option<Chapter> {
        if let Some(pos) = self.chapters.iter().position(|c| &c.id == id) {
            self.count -= 1;
            return Some(self.chapters.remove(pos));
        }
        return None;
    }
    /// 指定した名前のIDを返す
    pub fn get_id_by_name(&self, title:&str) -> Option<Uuid> {
        self.chapters.iter().find(|c| c.title == title).map(|c| c.id)
    }
}
#[derive(Debug,Clone,PartialEq)]
pub struct Chapter{
    /// チャプターのID（UUID v7）
    pub id: Uuid,
    /// チャプターのusedがfalseのときに自動削除されないようにするフラグ
    /// - true: 保護
    /// - false: 自動削除対象
    pub locked:bool,
    /// チャプターの使用フラグ
    pub used:bool,
    /// チャプターのタイトル
    pub title: String,
    /// チャプターの簡易説明
    pub simple_description: String,
    /// チャプターの詳細説明
    pub detailed_description: String,
}
impl Chapter {
    pub fn new(title:String) -> Self {
        Self {
            id:Uuid::now_v7(),
            locked:false,
            used:true,
            title:title,
            simple_description:String::new(),
            detailed_description:String::new(),
        }
    }
    pub fn edit_title(&mut self, new_title:String) {
        self.title = new_title;
    }
    pub fn edit_simple_description(&mut self, new_simple_description:String) {
        self.simple_description = new_simple_description;
    }
    pub fn edit_detailed_description(&mut self, new_detailed_description:String) {
        self.detailed_description = new_detailed_description;
    }
    pub fn toggle_lock(&mut self) {
        self.locked = !self.locked;
    }
    pub fn toggle_used(&mut self) {
        self.used = !self.used;
    }
}