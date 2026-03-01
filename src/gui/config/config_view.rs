use dioxus::prelude::*;
use crate::gui::config::{LabeledContainer,CheckboxItem};
use crate::model::ApplicationConfig;

/// ビューの表示設定UI
#[component]
pub fn ScriptLineSettings() -> Element {
    let mut data_config = use_context::<Signal<ApplicationConfig>>();
    rsx! {
        LabeledContainer {
            label:"スクリプトラインの表示設定",
            element: rsx! {
                CheckboxItem {
                    label: "行番号の表示",
                    checked: data_config.read().view.show_line_numbers,
                    on_change: move |checked| {
                        data_config.write().update_view_visibility(|view| {
                            view.show_line_numbers = checked;
                        });
                    }
                }
            }
        }
    }
}
