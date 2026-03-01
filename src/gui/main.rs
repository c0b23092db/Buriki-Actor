mod component_editdialog;
pub use component_editdialog::{EditScenario,EditCharacter,EditChapter};

mod mainside;
mod leftside;
mod component_tab;
mod component_scriptline;
use crate::gui::main::mainside::{ScriptLineView,ScriptLineForm};
use crate::gui::main::leftside::{HeaderSoftware,MoveConfigButton,DetailsScenario, DetailsCharacter, DetailsChapter};

use dioxus::prelude::*;
use dioxus_desktop::use_muda_event_handler;
use crate::Route;
use crate::gui::{MENU_NEW, MENU_OPEN, MENU_SAVE, MENU_SAVE_AS};
use crate::model::{ApplicationConfig,Theme};
use buriki_system::model::{ProjectState,KindScriptLine};
use crate::model::ApplicationState;
use rfd::FileDialog;

fn action_new_project(mut data_project: Signal<ProjectState>, mut data_application: Signal<ApplicationState>) {
    data_project.write().new_project();
    data_application.write().project_file_path = None;
}

fn action_save_project(mut data_project: Signal<ProjectState>, mut data_application: Signal<ApplicationState>) {
    if data_application.read().project_file_path.is_none() {
        let file = FileDialog::new()
            .add_filter("Buriki Project", &["md"])
            .save_file();
        if let Some(path) = file {
            data_application.write().project_file_path = Some(path.clone());
            if let Err(err) = data_project.write().save_project(path) {
                eprintln!("保存に失敗しました: {err}");
            }
        }
    } else if let Some(path) = data_application.read().project_file_path.clone() {
        if let Err(err) = data_project.write().save_project(path) {
            eprintln!("保存に失敗しました: {err}");
        }
    }
}

fn action_save_project_as(mut data_project: Signal<ProjectState>, mut data_application: Signal<ApplicationState>) {
    let file = FileDialog::new()
        .add_filter("Buriki Project", &["md"])
        .save_file();
    if let Some(path) = file {
        data_application.write().project_file_path = Some(path.clone());
        if let Err(err) = data_project.write().save_project(path) {
            eprintln!("名前を付けて保存に失敗しました: {err}");
        }
    }
}

fn action_open_project(mut data_project: Signal<ProjectState>, mut data_application: Signal<ApplicationState>) {
    let file = FileDialog::new()
        .add_filter("Buriki Project", &["md"])
        .pick_file();
    if let Some(file) = file {
        data_application.write().project_file_path = Some(file.clone());
        if let Err(err) = data_project.write().load_project(file) {
            eprintln!("読み込みに失敗しました: {err}");
        }
    }
}

#[component]
pub fn MainLayout() -> Element {
    rsx!{
        Main{}
        Outlet::<Route>{}
    }
}

#[component]
pub fn Main() -> Element {
    let mut data_config = use_context::<Signal<ApplicationConfig>>();
    let mut data_project = use_context::<Signal<ProjectState>>();
    let mut data_application = use_context::<Signal<ApplicationState>>();
    let mut is_show_sidebar = use_signal(|| true);

    use_muda_event_handler(move |event| match event.id.as_ref() {
        MENU_NEW => action_new_project(data_project, data_application),
        MENU_OPEN => action_open_project(data_project, data_application),
        MENU_SAVE => action_save_project(data_project, data_application),
        MENU_SAVE_AS => action_save_project_as(data_project, data_application),
        _ => {}
    });

    rsx! {
        main{
            "data-theme":"{data_config.read().colortheme}",
            style:"background-color:var(--window-bg);color:var(--window-text);",
            class: "h-dvh flex",
            id: "main-area",
            tabindex: -1,
            // TODO: `Ctrl + n` 新規プロジェクト作成処理実装
            // TODO: `Ctrl + o` プロジェクト開く処理実装
            // TODO: `Ctrl + s` 保存処理実装
            // TODO: `Ctrl + l` カーソルを行入力欄に移動させる処理実装
            onkeydown:move|event| {
                // デバッグ：カラーテーマの変更 //
                if data_config.read().debug_mode{
                    if event.modifiers().ctrl() && event.key() == Key::Character("d".to_string()) {
                        let current_theme = data_config.read().colortheme;
                        data_config.write().colortheme = match current_theme {
                            Theme::Black => Theme::White,
                            Theme::White => Theme::Black,
                            _ => current_theme, // その他のテーマは切り替えなし
                        };
                    }
                }
                // Sidebarの表示・非表示切替 //
                if event.modifiers().alt() && event.key() == Key::Character("s".to_string()) {
                    if *is_show_sidebar.read() {
                        is_show_sidebar.set(false);
                    } else {
                        is_show_sidebar.set(true);
                    }
                }
                // Undo / Redo //
                if event.modifiers().ctrl() && event.key() == Key::Character("z".to_string()) {
                    data_project.write().undo();
                }
                if event.modifiers().ctrl() && event.key() == Key::Character("y".to_string()) {
                    data_project.write().redo();
                }
                // 画面切り替え //
                if event.modifiers().ctrl() && event.key() == Key::Character(".".to_string()) {
                    use_navigator().push(Route::ConfigPage{});
                }
                // 新規作成 //
                if event.modifiers().ctrl() && event.key() == Key::Character("n".to_string()) {
                    action_new_project(data_project, data_application);
                }
                // 保存 //
                if event.modifiers().ctrl() && event.key() == Key::Character("s".to_string()) {
                    action_save_project(data_project, data_application);
                }
                if event.modifiers().ctrl() && event.modifiers().shift() && event.key() == Key::Character("S".to_string())
                {
                    action_save_project_as(data_project, data_application);
                }
                // 読み込み //
                if event.modifiers().ctrl() && event.key() == Key::Character("o".to_string()) {
                    action_open_project(data_project, data_application);
                }
                // タブの切り替え //
                if event.modifiers().ctrl() && event.key() == Key::Character("1".to_string()) && data_config.read().tab.show_dialogue_tab
                {
                    data_application.write().change_tab(KindScriptLine::Dialogue);
                }
                if event.modifiers().ctrl() && event.key() == Key::Character("2".to_string()) && data_config.read().tab.show_narration_tab
                {
                    data_application.write().change_tab(KindScriptLine::Narration);
                }
                if event.modifiers().ctrl() && event.key() == Key::Character("3".to_string()) && data_config.read().tab.show_stagedirection_tab
                {
                    data_application.write().change_tab(KindScriptLine::StageDirection);
                }
                if event.modifiers().ctrl() && event.key() == Key::Character("4".to_string()) && data_config.read().tab.show_bgm_tab
                {
                    data_application.write().change_tab(KindScriptLine::Bgm);
                }
                if event.modifiers().ctrl() && event.key() == Key::Character("5".to_string()) && data_config.read().tab.show_soundeffect_tab
                {
                    data_application.write().change_tab(KindScriptLine::Se);
                }
                if event.modifiers().ctrl() && event.key() == Key::Character("6".to_string()) && data_config.read().tab.show_chapter_tab
                {
                    data_application.write().change_tab(KindScriptLine::Chapter);
                }
                if event.modifiers().ctrl() && event.key() == Key::Character("0".to_string())
                {
                    data_application.write().change_tab(KindScriptLine::None);
                }
                // 入力フォームにフォーカス //
                if event.modifiers().ctrl() && event.key() == Key::Character("l".to_string())
                {
                }
            },
            if *is_show_sidebar.read() {
                aside {
                    class:"w-100 overflow-y-auto p-1 shadow-xs",
                    DetailsScenario{}
                    BorderLine{}
                    DetailsCharacter{}
                    BorderLine{}
                    DetailsChapter{}
                    BorderLine{}
                    HeaderSoftware{software:data_config.read().software,version:data_application.read().version}
                    MoveConfigButton{}
                    if data_config.read().debug_mode {
                        Go_DebugPage{}
                    }
                }
            }
            article {
                class:"w-full flex flex-col",
                ScriptLineView{}
                if data_application.read().now_tab != KindScriptLine::None {
                    ScriptLineForm{
                        now_tab:data_application.read().now_tab.clone(),
                    }
                }
            }
        }
    }
}

#[component]
fn BorderLine() -> Element {
    rsx!{
        div{
            class:"border border-gray-500 my-1",
        }
    }
}

#[component]
fn Go_DebugPage() -> Element {
    rsx!{
        Link {
            style:"background-color:var(--leftbutton-bg);color:var(--window-text);",
            class:"font-bold p-1 mt-1",
            to:Route::DebugPage{},
            "デバッグページ"
        }
    }
}
