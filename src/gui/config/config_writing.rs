use dioxus::prelude::*;
use crate::gui::config::{LabeledContainer,CheckboxItem};
use crate::model::ApplicationConfig;

/// 執筆に関する設定UI
#[component]
pub fn WritingSettings() -> Element {
    rsx! {
        LabeledContainer {
            label:"執筆設定",
            element: element()
        }
    }
}

#[component]
fn element() -> Element {
    let mut data_config = use_context::<Signal<ApplicationConfig>>();
    rsx!{
        div {
            style: "color:var(--window-text)",
            class: "p-2 rounded text-sm bg-red-500",
            p { "💡 自動追加が有効な場合、存在しないキャラクターやチャプターを入力すると自動的にリストに追加されます。" }
        }
        CheckboxItem {
            label: "新しいキャラクターを自動追加",
            checked: data_config.read().writing.auto_add_character,
            on_change: move |checked| {
                data_config.write().update_writing_visibility(|writing| {
                    writing.auto_add_character = checked;
                });
            }
        }
        CheckboxItem {
            label: "新しいチャプターを自動追加",
            checked: data_config.read().writing.auto_add_chapter,
            on_change: move |checked| {
                data_config.write().update_writing_visibility(|writing| {
                    writing.auto_add_chapter = checked;
            });
            }
        }
        // CheckboxItem {
        //     label: "チャプターの重複を禁止",
        //     checked: data_config.read().writing.unique_chapter,
        //     on_change: move |checked| {
        //         data_config.write().update_writing_visibility(|writing| {
        //             writing.unique_chapter = checked;
        //         });
        //     }
        // }
    }
}