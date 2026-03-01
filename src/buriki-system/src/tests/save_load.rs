/// 読み込みに関するテスト

#[cfg(test)]
mod tests {
    use std::fs;
    use rand::RngExt;

    use crate::model::ScriptLine;
    use crate::model::ProjectData;
    use crate::core::project_save::save;
    use crate::core::project_load::load;
    const TEST_EXAMPLE_PATH:&str = "output/save_and_load_example.md";

    #[test]
    /// save関数とload関数が正常に動作するかをチェックするテスト
    fn save_and_load() {
        let project = ProjectData::new();
        save(&project, TEST_EXAMPLE_PATH).unwrap();
        let loaded_project = load(TEST_EXAMPLE_PATH).unwrap();
        assert_eq!(loaded_project.version, project.version);
        fs::remove_file(TEST_EXAMPLE_PATH).unwrap();
    }

    #[test]
    /// ランダムなデータを保存して読み込むテスト
    fn ramdom_save_and_load() {
        use crate::model::KindScriptLine;
        use crate::model::Character;
        use std::fs::remove_file;
        use rand::Rng;
        let mut rng = rand::rng();
        let mut project = ProjectData::new();
        let file_path = format!("output/random_example_{}.md", rng.next_u32());
        project.scenario.title = format!("Title_{}", rng.next_u32());
        project.scenario.author = format!("Author_{}", rng.next_u32());
        project.scenario.simple_description = format!("Simple_{}", rng.next_u32());
        project.scenario.detailed_description = format!("Detailed_{}", rng.next_u32());
        for _ in 0..rng.random_range(5..=15) {
            let character_name = format!("Character_{}", rng.next_u32());
            project.characters.push(Character::new(character_name.clone()));
            project.characters.characters.last_mut().unwrap().actor = format!("Actor_{}", rng.next_u32());
            project.characters.characters.last_mut().unwrap().simple_description = format!("Simple_{}", rng.next_u32());
            project.characters.characters.last_mut().unwrap().detailed_description = format!("Detailed_{}", rng.next_u32());
            let id = project.characters.characters.last().unwrap().id;
            let text = format!("Line content {}", rng.next_u32());
            project.lines.push(ScriptLine::new_dialogue(id, &text));
        }
        save(&project, &file_path).expect("Failed to save project");
        let loaded_project = load(&file_path).expect("Failed to load project");
        assert_eq!(loaded_project.scenario.title, project.scenario.title);
        for (loaded_char, original_char) in loaded_project.characters.characters.iter().zip(project.characters.characters.iter()) {
            assert_eq!(loaded_char.name, original_char.name);
            assert_eq!(loaded_char.actor, original_char.actor);
            assert_eq!(loaded_char.simple_description, original_char.simple_description);
            assert_eq!(loaded_char.detailed_description, original_char.detailed_description);
        }
        for (loaded_line, original_line) in loaded_project.lines.lines.iter().zip(project.lines.lines.iter()) {
            assert_eq!(loaded_line.get_content(), original_line.get_content());
        }
        remove_file(&file_path).expect("Failed to remove test file");
    }
}