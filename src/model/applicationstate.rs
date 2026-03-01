use buriki_system::model::KindScriptLine;
use std::path::PathBuf;

/// # アプリケーション状態
#[derive(Clone)]
pub struct ApplicationState {
    /// バージョン
    pub version: &'static str,
    /// 最後に保存したファイルパス
    pub project_file_path:Option<PathBuf>,
    /// 入力中フラグ
    pub is_inputting:bool,
    /// IME入力中フラグ
    pub is_ime:bool,
    /// 現在のタブ
    pub now_tab:KindScriptLine,
    /// シナリオ表示フラグ
    pub is_show_scenario_details:bool,
    /// 登場人物表示フラグ
    pub is_show_character_details:bool,
    /// シーン表示フラグ
    pub is_show_chapter_details:bool,

    // TODO: ドラッグ状態
    // pub is_dragging:bool,
    // pub where_drag:Option<WhereDrag>,
    // pub kind_drag:Option<KindScriptLine>,
    // pub drag_sprictline:Option<ScriptLine>,
}
impl ApplicationState {
    pub fn new() -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION"),
            project_file_path:None,
            is_inputting:false,
            is_ime:false,
            now_tab:KindScriptLine::Dialogue,
            is_show_scenario_details:false,
            is_show_character_details:false,
            is_show_chapter_details:false,
            // is_dragging:false,
            // drag_sprictline:ScriptLine::none(),
        }
    }
    pub fn toggle_show_scenario_details(&mut self) {
        self.is_show_scenario_details = !self.is_show_scenario_details;
    }
    pub fn toggle_show_character_details(&mut self) {
        self.is_show_character_details = !self.is_show_character_details;
    }
    pub fn toggle_show_chapter_details(&mut self) {
        self.is_show_chapter_details = !self.is_show_chapter_details;
    }
    pub fn change_tab(&mut self, new_tab:KindScriptLine) {
        self.now_tab = new_tab;
    }
    pub fn set_is_ime(&mut self, is_ime:bool) {
        self.is_ime = is_ime;
    }
    pub fn set_is_inputting(&mut self, is_inputting:bool) {
        self.is_inputting = is_inputting;
    }
}