#[derive(Clone)]
pub struct ApplicationConfig {
    /// ソフトウェア名
    pub software:&'static str,
    /// バージョン
    pub version:&'static str,
    /// デバッグモード
    pub debug_mode:bool,
    // ウィンドウ設定
    pub window: SizeConfig,
    /// カラーテーマ設定
    pub colortheme: Theme,
    pub view: ViewConfig,
    pub tab: ScriptLineTab,
    pub writing: WritingConfig,
}
#[derive(Clone, Copy, PartialEq)]
/// # テーマ設定列挙型
pub enum Theme {
    System,
    White,
    Black,
    Nightblue,
}
impl std::fmt::Display for Theme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let label = match self {
            Theme::System => "System",
            Theme::White => "White",
            Theme::Black => "Black",
            Theme::Nightblue => "NightBlue",
        };
        write!(f, "{label}")
    }
}
impl Theme {
    pub fn iter() -> impl Iterator<Item = Theme> {
        [
            Theme::System,
            Theme::White,
            Theme::Black,
            Theme::Nightblue
        ].into_iter()
    }
}

/// # ウィンドウ設定
#[derive(Clone)]
pub struct SizeConfig{
    // ウィンドウサイズ //
    pub window_width: u32,
    pub window_height: u32,
    pub sidebar_width: u32,
}
/// # タブの表示設定
#[derive(Clone)]
pub struct ScriptLineTab{
    /// 起動時のタブ
    pub show_dialogue_tab: bool,
    pub show_narration_tab: bool,
    pub show_stagedirection_tab: bool,
    pub show_bgm_tab: bool,
    pub show_soundeffect_tab: bool,
    pub show_chapter_tab: bool,
}
/// 表示設定
#[derive(Clone)]
pub struct ViewConfig {
    /// 行番号の表示
    pub show_line_numbers: bool,
}
/// 執筆設定
#[derive(Clone)]
pub struct WritingConfig {
    /// キャラクターの自動追加
    pub auto_add_character: bool,
    /// チャプターの自動追加
    pub auto_add_chapter: bool,
    /// チャプターの重複禁止
    pub unique_chapter: bool,
}

impl ApplicationConfig {
    pub fn new() -> Self {
        Self {
            software:"ブリキアクター",
            version:"0.0.0",
            debug_mode:true,
            colortheme: Theme::White,
            window:SizeConfig {
                window_width: 1280,
                window_height: 720,
                sidebar_width: 300,
            },
            tab:ScriptLineTab {
                show_dialogue_tab: true,
                show_narration_tab: true,
                show_stagedirection_tab: true,
                show_bgm_tab: true,
                show_soundeffect_tab: true,
                show_chapter_tab: true,
            },
            view:ViewConfig {
                show_line_numbers: true,
            },
            writing:WritingConfig {
                auto_add_character: true,
                auto_add_chapter: true,
                unique_chapter: true,
            },
        }
    }

    /// テーマを変更
    pub fn set_theme(&mut self, theme: Theme) {
        self.colortheme = theme;
    }

    /// タブ表示設定を変更
    pub fn update_tab_visibility(&mut self, updates: impl Fn(&mut ScriptLineTab)) {
        updates(&mut self.tab);
    }
    /// 表示設定を変更
    pub fn update_view_visibility(&mut self, updates: impl Fn(&mut ViewConfig)) {
        updates(&mut self.view);
    }
    /// 執筆設定を変更
    pub fn update_writing_visibility(&mut self, updates: impl Fn(&mut WritingConfig)) {
        updates(&mut self.writing);
    }
}
