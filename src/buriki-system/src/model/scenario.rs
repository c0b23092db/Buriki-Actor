#[derive(Default,Debug,Clone,PartialEq)]
pub struct Scenario {
    pub title: String,
    pub author: String,
    pub simple_description: String,
    pub detailed_description: String,
}

impl Scenario {
    pub fn new(title:String) -> Self {
        Self {
            title,
            author: String::new(),
            simple_description: String::new(),
            detailed_description: String::new(),
        }
    }
    pub fn sample() -> Self {
        Self {
            title: "ブリキアクター".to_string(),
            author: "いかた".to_string(),
            simple_description: "公式のサンプル台本".to_string(),
            detailed_description: "詳細情報は存在しない".to_string(),
        }
    }
}