/// 実際の動作環境を想定するテスト

#[cfg(test)]
mod creat {
    use crate::about::EXAMPLE_PATH;
    #[test]
    fn remove_and_undo_character() {
        use crate::model::ProjectState;
        use crate::core::load;
        let mut project = ProjectState::new();
        project.data = load(EXAMPLE_PATH).unwrap();
        let one_line = project.data.lines.lines[9].clone();
        let two_line = project.data.lines.lines[10].clone();
        let id = one_line.get_id();
        project.remove_character(id);
        assert_eq!(project.data.characters.characters.len(), 2);
        assert_eq!(project.data.lines.lines.len(), 9);
        project.undo();
        assert_eq!(project.data.characters.characters.len(), 3);
        assert_eq!(project.data.lines.lines.len(), 11);
        assert_eq!(project.data.lines.lines[9], one_line);
        assert_eq!(project.data.lines.lines[10], two_line);
    }

    #[test]
    fn remove_and_undo_chapter() {
        use crate::model::ProjectState;
        use crate::core::load;
        let mut project = ProjectState::new();
        project.data = load(EXAMPLE_PATH).unwrap();
        let one_line = project.data.lines.lines[3].clone();
        let id = one_line.get_id();
        project.remove_chapter(id);
        assert_eq!(project.data.chapters.chapters.len(), 2);
        assert_eq!(project.data.lines.lines.len(), 10);
        project.undo();
        assert_eq!(project.data.chapters.chapters.len(), 3);
        assert_eq!(project.data.lines.lines.len(), 11);
        assert_eq!(project.data.lines.lines[3], one_line);
    }
}