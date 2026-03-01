/// 読み込みに関するテスト

#[cfg(test)]
mod test_load {
    use crate::core::project_load::load;
    use crate::about::{FILE_VERSION,EXAMPLE_PATH};
    use crate::model::ProjectData;

    #[test]
    /// load関数が正常に動作するかをチェックするテスト
    pub fn check_load() {
        let project = match load(EXAMPLE_PATH) {
            Ok(project) => project,
            Err(e) => panic!("Failed to load project: {:?}", e),
        };
        println!("Project loaded successfully: {:?}", project.scenario.title);
    }

    #[test]
    /// サンプルファイルの内容が正しく読み込まれるかをチェックするテスト
    fn load_example_file() {
        let result = load(EXAMPLE_PATH);
        match result {
            Ok(project) => {
                load_example_file_version(&project);
                load_example_file_scenario(&project);
                load_example_file_character(&project);
                load_example_file_chapter(&project);
                load_example_file_line(&project);
                println!("✅ All checks passed!");
            }
            Err(e) => {
                panic!("Failed to load file: {:?}", e);
            }
        }
    }
    /// サンプルファイルのバージョンが読み込まれているかチェック
    fn load_example_file_version(project:&ProjectData) {
        assert_eq!(project.version, FILE_VERSION);
    }
    /// サンプルファイルのシナリオ情報が読み込まれているかチェック
    fn load_example_file_scenario(project:&ProjectData) {
        assert_eq!(project.scenario.title, "脚本名");
        assert_eq!(project.scenario.author, "脚本者を入力する");
        assert_eq!(project.scenario.simple_description, "シナリオの簡略的な説明を入力する\n複数行の説明も改行して入力できる");
        assert_eq!(project.scenario.detailed_description, "シナリオの詳細的な説明を入力する\n複数行の説明も改行して入力できる");
    }
    /// サンプルファイルのキャラクターが読み込まれているかチェック
    fn load_example_file_character(project:&ProjectData) {
        assert_eq!(project.characters.characters.len(), 3);
        let buriki = project.characters.characters.iter().find(|c| c.name == "ブリキ").unwrap();
        assert_eq!(buriki.actor, "役者名を入力する");
        assert_eq!(buriki.simple_description, "登場人物の簡略的な説明を入力する");
        assert_eq!(buriki.detailed_description, "登場人物の詳細的な説明を入力する");
        let actor = project.characters.characters.iter().find(|c| c.name == "アクター");
        assert!(actor.is_some());
        assert_eq!(actor.unwrap().actor, "");
        assert_eq!(actor.unwrap().simple_description, "");
        assert_eq!(actor.unwrap().detailed_description, "");
        let actor = project.characters.characters.iter().find(|c| c.name == "人形師").unwrap();
    }
    /// サンプルファイルのチャプターが読み込まれているかチェック
    fn load_example_file_chapter(project:&ProjectData) {
        assert_eq!(project.chapters.chapters.len(), 3);
        let chapter = project.chapters.chapters.iter().find(|c| c.title == "序").unwrap();
        assert_eq!(project.chapters.chapters[0].title, "序");
        assert_eq!(chapter.simple_description, "チャプターの簡略的な説明を入力する");
        assert_eq!(chapter.detailed_description, "チャプターの詳細的な説明を入力する");
        assert_eq!(project.chapters.chapters[1].title, "破");
        assert_eq!(project.chapters.chapters[1].simple_description, "");
        assert_eq!(project.chapters.chapters[1].detailed_description, "");
        assert_eq!(project.chapters.chapters[2].title, "急");
    }
    /// サンプルファイルの行が読み込まれているかチェック
    fn load_example_file_line(project:&ProjectData) {
        use crate::model::KindScriptLine;
        assert_eq!(project.lines.lines.len(), 11);
        assert_eq!(project.lines.lines[0].mine_type(),KindScriptLine::Chapter);
        assert_eq!(project.get_name_by_index(0),Some("序".to_string()));
        assert_eq!(project.lines.lines[1].mine_type(),KindScriptLine::Dialogue);
        assert_eq!(project.get_name_by_index(1),Some("ブリキ".to_string()));
        assert_eq!(project.lines.lines[1].get_content(),"セリフはコロン区切りで入力されます".to_string());
        assert_eq!(project.lines.lines[2].mine_type(),KindScriptLine::Dialogue);
        assert_eq!(project.get_name_by_index(2),Some("アクター".to_string()));
        assert_eq!(project.lines.lines[2].get_content(),"セリフはコロン区切りで入力されます".to_string());
        assert_eq!(project.lines.lines[3].mine_type(),KindScriptLine::Chapter);
        assert_eq!(project.get_name_by_index(3),Some("破".to_string()));
        assert_eq!(project.lines.lines[4].mine_type(),KindScriptLine::Narration);
        assert_eq!(project.lines.lines[4].get_content(),"ナレーションは「ナレーション」か「N」で入力されます".to_string());
        assert_eq!(project.lines.lines[5].mine_type(),KindScriptLine::StageDirection);
        assert_eq!(project.lines.lines[5].get_content(),"ト書きは「ト書き」か「SD」で入力されます".to_string());
        assert_eq!(project.lines.lines[6].mine_type(),KindScriptLine::Bgm);
        assert_eq!(project.lines.lines[6].get_pathbuf().to_str().unwrap(),"sound.mp3");
        assert_eq!(project.lines.lines[6].get_content(),"「BGM」でBGMを入力できます".to_string());
        assert_eq!(project.lines.lines[7].mine_type(),KindScriptLine::Se);
        assert_eq!(project.lines.lines[7].get_pathbuf().to_str().unwrap(),"sound.mp3");
        assert_eq!(project.lines.lines[7].get_content(),"「SE」で効果音を入力できます".to_string());
        assert_eq!(project.lines.lines[0].mine_type(),KindScriptLine::Chapter);
        assert_eq!(project.get_name_by_index(8),Some("急".to_string()));
        assert_eq!(project.lines.lines[9].mine_type(),KindScriptLine::Dialogue);
        assert_eq!(project.get_name_by_index(9),Some("人形師".to_string()));
        assert_eq!(project.lines.lines[9].get_content(),"チャプターがデータにない場合、自動的に追加されます".to_string());
        assert_eq!(project.lines.lines[10].mine_type(),KindScriptLine::Dialogue);
        assert_eq!(project.get_name_by_index(10),Some("人形師".to_string()));
        assert_eq!(project.lines.lines[10].get_content(),"人物がデータにない場合、自動的に追加されます".to_string());
    }
}