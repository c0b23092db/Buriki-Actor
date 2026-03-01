use uuid::Uuid;
#[derive(Debug,Clone,PartialEq)]
pub struct Characters {
    pub characters: Vec<Character>,
    pub narration: Narration,
    pub count: usize,
}
impl Characters {
    pub fn new() -> Self {
        Self {
            characters: Vec::new(),
            narration: Narration::new(),
            count: 0,
        }
    }
    /// サンプルの登場人物データを取得する
    /// ## Example
    /// ```rust
    /// let characters = buriki_system::model::Characters::sample();
    /// println!("{:?}", characters);
    /// ```
    pub fn sample() -> Self {
        let mut characters = Self::new();
        characters.add_character("人形師");
        characters.characters[0].locked = true;
        characters.characters[0].actor = "ブリキアクター".to_string();
        characters.characters[0].simple_description = "簡易的な説明".to_string();
        characters.characters[0].detailed_description = "詳細的な説明".to_string();
        characters.add_character("ブリキ");
        characters.characters[1].actor = "ブリキアクター".to_string();
        characters.add_character("アクター");
        characters.characters[2].actor = "ブリキアクター".to_string();
        return characters;
    }
    /// 番号を振り分けた登場人物データを取得する
    /// ## Example
    /// ```rust
    /// let characters = buriki_system::model::Characters::number_sample();
    /// println!("{:?}", characters);
    /// ```
    pub fn number_sample() -> Self {
        let mut characters = Self::new();
        for count in 1..=50 {
            characters.add_character(format!("キャラクター{}",count).as_str());
        }
        return characters;
    }
    /// &strを引数とし、同じ名前のキャラクターがいなければ追加
    /// ## Example
    /// ```rust
    /// let mut characters = buriki_system::model::Characters::new();
    /// characters.add_character("A");
    /// characters.add_character("A");
    /// assert_eq!(characters.count, 1);
    /// ```
    pub fn add_character(&mut self, name:&str) -> bool {
        if !self.characters.iter().any(|c| c.name == name) {
            self.characters.push(Character::new(name.to_owned()));
            self.count += 1;
            return true;
        }
        return false;
    }
    /// Characterを引数とし、同じ名前のキャラクターがいなければ追加
    /// ## Example
    /// ```rust
    /// use buriki_system::model::{Characters,Character};
    /// let mut characters = Characters::new();
    /// characters.push(Character::new("A".to_string()));
    /// characters.push(Character::new("A".to_string()));
    /// assert_eq!(characters.count, 1);
    /// ```
    pub fn push(&mut self, character:Character) -> bool {
        if !self.characters.iter().any(|c| c.name == character.name) {
            self.characters.push(character);
            self.count += 1;
            return true;
        }
        return false;
    }
    /// Characterを引数とし、同じ名前のキャラクターがいなければ指定した位置に挿入
    /// ## Example
    /// ```rust
    /// use buriki_system::model::{Characters,Character};
    /// let mut characters = Characters::new();
    /// characters.add_character("A");
    /// characters.add_character("B");
    /// characters.insert(1, Character::new("C".to_string()));
    /// characters.insert(1, Character::new("C".to_string()));
    /// assert_eq!(characters.count, 3);
    /// assert_eq!(characters.characters[1].name, "C".to_string());
    /// ```
    pub fn insert(&mut self, index: usize, character:Character) -> bool {
        if !self.characters.iter().any(|c| c.name == character.name) {
            self.characters.insert(index, character);
            self.count += 1;
            return true;
        }
        return false;
    }
    /// 指定したIDの登場人物の名前を変更する
    /// ## Example
    /// ```rust
    /// let mut characters = buriki_system::model::Characters::new();
    /// characters.add_character("A");
    /// characters.add_character("C");
    /// let id = characters.characters[0].id;
    /// characters.edit_name(id,"B".to_string());
    /// assert_eq!(characters.characters[0].name,"B".to_string());
    /// let id = characters.characters[1].id;
    /// characters.edit_name(id,"C".to_string());
    /// assert_eq!(characters.characters[0].name,"B".to_string());
    /// ```
    pub fn edit_name(&mut self, id:Uuid, new_name:String) -> bool{
        // 同じ名前のキャラクターがいないか確認する
        if self.characters.iter().any(|c| c.name == new_name) {
            return false;
        }
        // 指定したIDのキャラクターの名前を変更する
        if let Some(c) = self.characters.iter_mut().find(|c| c.id == id) {
            c.edit_name(new_name);
            return true;
        }
        return false;
    }
    /// 指定したIDを削除する
    /// ## Example
    /// ### locked:falseの場合
    /// ```rust
    /// let mut characters = buriki_system::model::Characters::new();
    /// characters.add_character("A");
    /// characters.add_character("B");
    /// characters.get_id_by_name("A").as_ref().map(|id| characters.remove(id));
    /// assert_eq!(characters.characters[0].name,"B".to_string());
    /// ```
    /// ### locked:trueの場合
    /// ```rust
    /// let mut characters = buriki_system::model::Characters::new();
    /// characters.add_character("A");
    /// characters.characters[0].locked = true;
    /// characters.get_id_by_name("A").as_ref().map(|id| characters.remove(id));
    /// assert_eq!(characters.characters[0].name,"A".to_string());
    /// ```
    pub fn remove(&mut self, id:&Uuid) -> Option<Character> {
        if let Some(pos) = self.characters.iter().position(|c| c.id == *id) {
            if !self.characters[pos].locked {
                self.count -= 1;
                return Some(self.characters.remove(pos));
            }
        }
        return None;
    }
    /// 指定した名前のIDを返す
    pub fn get_id_by_name(&self, name:&str) -> Option<Uuid> {
        self.characters.iter().find(|c| c.name == name).map(|c| c.id)
    }
}
#[derive(Debug,Clone,PartialEq)]
pub struct Character {
    /// 登場人物のID（UUID v7）
    pub id: Uuid,
    /// 登場人物のcountが0のときに自動削除されないようにするフラグ
    /// - true: 保護
    /// - false: 自動削除対象
    pub locked:bool,
    /// 登場人物の名前
    pub name: String,
    /// 役者の名前
    pub actor: String,
    /// 登場人物の登場回数
    pub count: u32,
    /// 登場人物の簡易説明
    pub simple_description: String,
    /// 登場人物の詳細説明
    pub detailed_description: String,
}
impl Character {
    /// 登場人物データを新規作成する
    pub fn new(name:String) -> Self {
        Self {
            id:Uuid::now_v7(),
            locked:false,
            name:name,
            actor:String::new(),
            count:0,
            simple_description:String::new(),
            detailed_description:String::new(),
        }
    }
    /// 登場人物を追加する（count:1）
    pub fn push(name:String) -> Self {
        Self {
            id:Uuid::now_v7(),
            locked:false,
            name:name,
            actor:String::new(),
            count:1,
            simple_description:String::new(),
            detailed_description:String::new(),
        }
    }
    pub fn toggle_lock(&mut self) {
        self.locked = !self.locked;
    }
    pub fn countup(&mut self) {
        self.count += 1;
    }
    pub fn countdown(&mut self) {
        if 0 < self.count {
            self.count -= 1;
        }
    }
    pub fn edit_name(&mut self, new_name:String) {
        self.name = new_name;
    }
    pub fn edit_acotr(&mut self, new_actor:String) {
        self.actor = new_actor;
    }
}
#[derive(Debug,Clone,PartialEq)]
pub struct Narration {
    /// 役者の名前
    pub actor: String,
    /// 登場人物の登場回数
    pub count: u32,
}
impl Narration {
    pub fn new() -> Self {
        Self {
            actor:String::new(),
            count:0,
        }
    }
    pub fn countup(&mut self) {
        self.count += 1;
    }
    pub fn countdown(&mut self) {
        if 0 < self.count {
            self.count -= 1;
        }
    }
    pub fn edit_acotr(&mut self, new_actor:String) {
        self.actor = new_actor;
    }
}