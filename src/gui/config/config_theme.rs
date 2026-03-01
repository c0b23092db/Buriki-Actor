use dioxus::prelude::*;
use crate::model::{ApplicationConfig, Theme};
use crate::gui::config::component_config::LabeledContainer;

/// カラーテーマの選択UI
#[component]
pub fn ThemeSelector() -> Element {
    let mut data_config = use_context::<Signal<ApplicationConfig>>();
    rsx! {
        LabeledContainer {
            label:"カラーテーマ",
            element: rsx! {
                select {
                    style:"background-color:var(--window-bg);",
                    class: "border rounded p-2 w-full",
                    onchange: move |event| {
                        data_config.write().colortheme = match event.value().as_str() {
                            "White" => Theme::White,
                            "Black" => Theme::Black,
                            "NightBlue" => Theme::Nightblue,
                            _ => Theme::System,
                        };
                    },
                    for theme in Theme::iter() {
                        option {
                            value: theme.to_string(),
                            selected: data_config.read().colortheme == theme,
                            "{theme}"
                        }
                    }
                }
            }
        }
    }
}
