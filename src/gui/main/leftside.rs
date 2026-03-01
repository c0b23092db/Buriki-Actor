use dioxus::prelude::*;
use crate::Route;
use buriki_system::model::{ProjectState,Character,Chapter};
use crate::model::ApplicationState;

#[component]
pub fn HeaderSoftware(software:&'static str, version:&'static str) -> Element {
    rsx! {
        h1 {
            class: "text-2xl font-bold",
            "{software}"
        }
        h1 {
            class:"text-gray-500",
            "version {version}"
        }
    }
}
#[component]
pub fn MoveConfigButton() -> Element {
    rsx! {
        Link {
            style:"background-color:var(--leftbutton-bg);color:var(--window-text);",
            class:"font-bold p-1",
            to:Route::ConfigPage{},
            "設定"
        }
    }
}

/// # PanelScenario / 台本パネル
#[component]
pub fn DetailsScenario() -> Element {
    let mut data_config = use_context::<Signal<ApplicationState>>();
    let data_project = use_context::<Signal<ProjectState>>();
    rsx! {
        details {
            open: data_config.read().is_show_scenario_details,
            summary {
                style:"background-color:var(--window-bg);",
                class:"p-1 truncate",
                onclick:move|_| data_config.write().toggle_show_scenario_details(),
                "{data_project.read().data.scenario.title}"
            }
            p {
                class: "p-2",
                "{data_project.read().data.scenario.simple_description}"
            }
            button {
                style:"background-color:var(--button-bg);color:var(--button-text);",
                class:"font-bold px-4 w-full py-1",
                onclick:move|_| {
                    use_navigator().push(Route::EditScenario{ });
                },
                "編集"
            }
        }
    }
}

/// # PanelCharacter / 登場人物パネル
#[component]
pub fn DetailsCharacter() -> Element {
    let mut data_config = use_context::<Signal<ApplicationState>>();
    let mut data_project = use_context::<Signal<ProjectState>>();
    rsx!{
        ComponentDetails {
            summary:"登場人物",
            open:data_config.read().is_show_character_details,
            run:move|_| data_config.write().toggle_show_character_details(),
            element: rsx! {
                article {
                    class:"flex flex-col gap-1 mt-1",
                    for character in data_project.read().iter_characters() {
                        {
                            let id = character.id;
                            rsx!{
                                ComponentIterLink {
                                    text: character.name.clone(),
                                    to: Route::EditCharacter { id: id.to_string() }
                                }
                            }
                        }
                    }
                    ComponentForm {
                        placeholder:"キャラクター名",
                        run:move|name| data_project.write().add_character(Character::new(name)),
                    }
                }
            }
        }
    }
}

/// # PanelScene / シーンパネル
#[component]
pub fn DetailsChapter() -> Element {
    let mut data_config = use_context::<Signal<ApplicationState>>();
    let mut data_project = use_context::<Signal<ProjectState>>();
    rsx! {
        ComponentDetails {
            summary:"シーン",
            open:data_config.read().is_show_chapter_details,
            run:move|_| data_config.write().toggle_show_chapter_details(),
            element: rsx! {
                article {
                    class:"flex flex-col gap-1 mt-1",
                    for chapter in data_project.read().iter_chapters()
                    {
                        {
                            let id = chapter.id;
                            rsx! {
                                ComponentIterLink {
                                    text: chapter.title.clone(),
                                    to: Route::EditChapter { id: id.to_string() }
                                }
                            }
                        }
                    }
                    ComponentForm {
                        placeholder:"シーン名",
                        run:move|name| data_project.write().add_chapter(Chapter::new(name)),
                    }
                }
            }
        }
    }
}

#[component]
fn ComponentIterLink(text: String, to: Route) -> Element {
    rsx!{
        Link {
            style:"background-color:var(--leftbutton-bg);",
            class: "p-1 font-semibold truncate",
            to:to,
            "{text}"
        }
    }
}

#[component]
fn ComponentDetails(summary:&'static str,open:bool,run:EventHandler,element:Element) -> Element {
    rsx!{
        details {
            open:open,
            summary {
                style:"background-color:var(--window-bg);",
                class:"p-1 truncate",
                onclick:move|_| run(()),
                "{summary}"
            }
            { element }
        }
    }
}

#[component]
fn ComponentForm(placeholder:&'static str,run:EventHandler<String>) -> Element {
    let mut context = use_signal(|| String::new());
    rsx!{
        form {
            class: "flex gap-1",
            input {
                style:"color:var(--window-text);",
                class: "w-full p-1 border border-gray-500 rounded resize-none",
                required: true,
                type: "r#text",
                placeholder: "{placeholder}",
                value: "{context}",
                oninput:move|event| {
                    context.set(event.value());
                },
            }
            button {
                style:"background-color:var(--button-bg);color:var(--button-text);",
                class: "font-bold px-4",
                disabled: context().is_empty(),
                onclick: move |_| {
                    run(context().clone());
                    context.set(String::new());
                },
                "追加"
            }
        }
    }
}