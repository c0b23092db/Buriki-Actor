/// メニューバーのコンポーネント
use dioxus::desktop::muda::{Menu, MenuItem, PredefinedMenuItem, Submenu};

pub const MENU_NEW: &str = "file.new";
pub const MENU_OPEN: &str = "file.open";
pub const MENU_SAVE: &str = "file.save";
pub const MENU_SAVE_AS: &str = "file.save_as";

pub fn build_menu() -> Menu {
    let menu = Menu::new();

    // File メニュー
    let file_menu = Submenu::new("ファイル", true);
    let new_file = MenuItem::with_id(MENU_NEW, "新しいプロジェクト", true, None);
    let open_file = MenuItem::with_id(MENU_OPEN, "ファイルを開く", true, None);
    let save_file = MenuItem::with_id(MENU_SAVE, "ファイルを保存", true, None);
    let save_as_file = MenuItem::with_id(MENU_SAVE_AS, "名前を付けて保存", true, None);

    file_menu
        .append_items(&[
            &new_file,
            &open_file,
            &save_file,
            &save_as_file,
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::quit(Some("終了")),
        ])
        .unwrap();

    // Edit メニュー（カット/コピー/ペーストなどを OS 標準で）
    let edit_menu = Submenu::new("編集", true);
    edit_menu
        .append_items(&[
            &PredefinedMenuItem::undo(None),
            &PredefinedMenuItem::redo(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::cut(None),
            &PredefinedMenuItem::copy(None),
            &PredefinedMenuItem::paste(None),
            &PredefinedMenuItem::select_all(None),
        ])
        .unwrap();

    menu.append_items(&[&file_menu, &edit_menu]).unwrap();

    return menu;
}
