use dioxus::prelude::*;
use crate::gui::config::{LabeledContainer,CheckboxItem};
use crate::model::ApplicationConfig;

/// タブの表示設定UI
#[component]
pub fn TabSettings() -> Element {
    let mut data_config = use_context::<Signal<ApplicationConfig>>();
    rsx! {
        LabeledContainer {
            label:"タブの表示設定",
            element: rsx! {
                CheckboxItem {
                    label: "セリフ",
                    checked: data_config.read().tab.show_dialogue_tab,
                    on_change: move |checked| {
                        data_config.write().update_tab_visibility(|tab| {
                            tab.show_dialogue_tab = checked;
                        });
                    }
                }
                CheckboxItem {
                    label: "ナレーション",
                    checked: data_config.read().tab.show_narration_tab,
                    on_change: move |checked| {
                        data_config.write().update_tab_visibility(|tab| {
                            tab.show_narration_tab = checked;
                        });
                    }
                }
                CheckboxItem {
                    label: "ト書き",
                    checked: data_config.read().tab.show_stagedirection_tab,
                    on_change: move |checked| {
                        data_config.write().update_tab_visibility(|tab| {
                            tab.show_stagedirection_tab = checked;
                        });
                    }
                }
                CheckboxItem {
                    label: "BGM",
                    checked: data_config.read().tab.show_bgm_tab,
                    on_change: move |checked| {
                        data_config.write().update_tab_visibility(|tab| {
                            tab.show_bgm_tab = checked;
                        });
                    }
                }
                CheckboxItem {
                    label: "SE",
                    checked: data_config.read().tab.show_soundeffect_tab,
                    on_change: move |checked| {
                        data_config.write().update_tab_visibility(|tab| {
                            tab.show_soundeffect_tab = checked;
                        });
                    }
                }
                CheckboxItem {
                    label: "チャプター",
                    checked: data_config.read().tab.show_chapter_tab,
                    on_change: move |checked| {
                        data_config.write().update_tab_visibility(|tab| {
                            tab.show_chapter_tab = checked;
                        });
                    }
                }
            }
        }
    }
}
