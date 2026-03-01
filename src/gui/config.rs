use dioxus::prelude::*;
use crate::Route;
use crate::model::ApplicationConfig;
use crate::model::ApplicationState;

mod component_config;
use crate::gui::config::component_config::{LabeledContainer,CheckboxItem};

mod config_view;
use crate::gui::config::config_view::ScriptLineSettings;
mod config_tab;
use crate::gui::config::config_tab::TabSettings;
mod config_theme;
use crate::gui::config::config_theme::ThemeSelector;
mod config_writing;
use crate::gui::config::config_writing::WritingSettings;

#[component]
pub fn ConfigPage() -> Element {
    let data_config = use_context::<Signal<ApplicationConfig>>();
    let mut data_application = use_context::<Signal<ApplicationState>>();
    rsx! {
        main{
            "data-theme":"{data_config.read().colortheme}",
            style:"background-color:var(--window-bg);color:var(--window-text);",
            class:"flex h-dvh overflow-y-auto",
            tabindex: -1,
            onkeydown:move|event| {
                if event.modifiers().ctrl() && event.key() == Key::Character(".".to_string()) {
                    use_navigator().push(Route::Main{});
                }
            },
            // 左サイドバー - ナビゲーション
            article{
                class:"w-100 p-1 shadow-xs",
                Link {
                    style:"background-color:var(--leftbutton-bg)",
                    class: "font-bold p-1",
                    to:Route::Main{},
                    "← メイン画面に戻る"
                }
                h1{
                    class: "text-4xl p-2 font-bold",
                    "設定画面"
                }
                h2 {
                    class: "block p-2 rounded text-2xl font-semibold",
                    "カラーテーマ"
                }
                h2 {
                    class: "block p-2 rounded text-2xl font-semibold",
                    "タブの表示"
                }
                h2 {
                    class: "block p-2 rounded text-2xl font-semibold",
                    "執筆設定"
                }
            }
            div {
                class: "border border-gray-500",
            }
            // 右メインエリア - 設定内容
            article{
                style:"background-color:var(--window-bg);",
                class: "w-full overflow-y-auto",
                ThemeSelector {}
                TabSettings {}
                ScriptLineSettings {}
                WritingSettings {}
                // 保存ボタン
                button {
                    style:"background-color:var(--button-bg);color:var(--button-text);",
                    class: "w-full p-2 font-semibold",
                    onclick: move |_| {
                        // TODO: 設定を保存
                        println!("設定を保存する機構");
                    },
                    "設定を出力"
                }
            }
        }
    }
}
