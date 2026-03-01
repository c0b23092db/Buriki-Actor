/// 保存に関するテスト

#[cfg(test)]
mod test_save {
    use std::fs;
    use crate::model::ProjectData;
    use crate::core::project_save::save;
    use crate::about::{TEST_PATH,CREATS_EXAMPLE_PATH};

    #[test]
    /// save関数が正常に動作するかをチェックするテスト
    pub fn check_save() {
        let project = ProjectData::new();
        save(&project, TEST_PATH).unwrap();
        // ファイルが存在することを確認
        assert!(fs::metadata(TEST_PATH).is_ok());
        // ファイルを削除
        fs::remove_file(TEST_PATH).unwrap();
    }

    #[test]
    /// サンプルファイルを生成するためのテスト
    pub fn new_example() {
        use std::path::PathBuf;
        use crate::tests::create_example_data;
        let project = create_example_data();
        save(&project, CREATS_EXAMPLE_PATH).unwrap();
        assert!(fs::metadata(CREATS_EXAMPLE_PATH).is_ok());
    }
}