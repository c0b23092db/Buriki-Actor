//! 登場人物の編集ダイアログ

use dioxus::prelude::*;
use crate::Route;
use crate::model::ApplicationConfig;
use buriki_system::model::ProjectState;
use uuid::Uuid;

#[component]
pub fn EditScenario() -> Element {
    let mut data_project = use_context::<Signal<ProjectState>>();
    rsx!{
        ComponentDialog {
            h1text:"📝台本編集",
            element:rsx!{
                EditArea{
                    h2text:"タイトル",
                    textarea:false,
                    value:data_project.read().data.scenario.title.clone(),
                    run:move|value:String| data_project.write().edit_scenario_title(value),
                }
                EditArea{
                    h2text:"脚本家",
                    textarea:false,
                    value:data_project.read().data.scenario.author.clone(),
                    run:move|value:String| data_project.write().edit_scenario_author(value),
                }
                EditArea{
                    h2text:"簡略概要",
                    textarea:true,
                    value:data_project.read().data.scenario.simple_description.clone(),
                    run:move|value:String| data_project.write().edit_scenario_simple_description(value),
                }
                EditArea{
                    h2text:"詳細概要",
                    textarea:true,
                    value:data_project.read().data.scenario.detailed_description.clone(),
                    run:move|value:String| data_project.write().edit_scenario_detailed_description(value),
                }
            }
        }
    }
}

#[component]
pub fn EditCharacter(id:String) -> Element {
    let mut data_project = use_context::<Signal<ProjectState>>();
    let character = match data_project.read().get_character_by_id(Uuid::parse_str(&id)?) {
        Some(character) => character,
        None => return rsx!{
            ComponentDialog {
                h1text:"エラー",
                element:rsx!{
                    p { "id:{id}" }
                    p { "指定されたIDのキャラクターが見つかりませんでした。" }
                }
            }
        },
    };
    rsx!{
        ComponentDialog {
            h1text:"👤登場人物編集",
            element:rsx!{
                p { "登場回数: {character.count}" }
                EditArea{
                    h2text:"名前",
                    textarea:false,
                    value:character.name.clone(),
                    run:move|value:String| data_project.write().edit_character_name(character.id, value),
                }
                EditArea{
                    h2text:"役者",
                    textarea:false,
                    value:character.actor.clone(),
                    run:move|value:String| data_project.write().edit_character_actor(character.id, value),
                }
                EditArea{
                    h2text:"簡略説明",
                    textarea:true,
                    value:character.simple_description.clone(),
                    run:move|value:String| data_project.write().edit_character_simple_description(character.id, value),
                }
                EditArea{
                    h2text:"詳細説明",
                    textarea:true,
                    value:character.detailed_description.clone(),
                    run:move|value:String| data_project.write().edit_character_detailed_description(character.id, value),
                }
                DeleteButton{
                    run:move|_| data_project.write().remove_character(character.id),
                }
            }
        }
    }
}

#[component]
pub fn EditChapter(id:String) -> Element {
    let mut data_project = use_context::<Signal<ProjectState>>();
    let chapter = match data_project.read().get_chapter_by_id(Uuid::parse_str(&id)?) {
        Some(chapter) => chapter,
        None => return rsx!{
            ComponentDialog {
                h1text:"エラー",
                element:rsx!{
                    p { "id:{id}" }
                    p { "指定されたIDのチャプターが見つかりませんでした。" }
                }
            }
        },
    };
    rsx!{
        ComponentDialog {
            h1text:"📕チャプター編集",
            element:rsx!{
                EditArea{
                    h2text:"タイトル",
                    textarea:false,
                    value:chapter.title.clone(),
                    run:move|value:String| data_project.write().edit_chapter_title(chapter.id, value),
                }
                EditArea{
                    h2text:"簡略説明",
                    textarea:true,
                    value:chapter.simple_description.clone(),
                    run:move|value:String| data_project.write().edit_chapter_simple_description(chapter.id, value),
                }
                EditArea{
                    h2text:"詳細説明",
                    textarea:true,
                    value:chapter.detailed_description.clone(),
                    run:move|value:String| data_project.write().edit_chapter_detailed_description(chapter.id, value),
                }
                DeleteButton{
                    run:move|_| data_project.write().remove_chapter(chapter.id),
                }
            }
        }
    }
}

#[component]
fn ComponentDialog(h1text:&'static str,element:Element) -> Element {
    let data_config = use_context::<Signal<ApplicationConfig>>();
    rsx!{
        span {
            class:"fixed w-full h-full bg-black/50",
            onclick: move |_| {
                use_navigator().push(Route::Main{});
            },
        }
        article {
            "data-theme":"{data_config.read().colortheme}",
            style:"background-color:var(--window-bg);color:var(--window-text);",
            class:"w-[90vw] h-[90vh] absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 shadow-2xl rounded p-2 overflow-auto",
            onkeydown:move|event| {
                println!("TODO キーボードショートカットの認識");
                if event.key() == Key::Escape {
                    println!("Escapeキーが押されました。ダイアログを閉じます。");
                    use_navigator().push(Route::Main{});
                }
            },
            div  {
                class:" flex items-center justify-between mb-2 select-none",
                h1 {
                    class:" text-2xl font-bold flex-shrink-0",
                    "{h1text}"
                }
                button {
                    style:"color:var(--button-text);",
                    class:"bg-red-500 hover:bg-red-600 p-2",
                    onclick: move |_| {
                        use_navigator().push(Route::Main{});
                    },
                    "閉じる"
                }
            }
            div {
                class:"border border-gray-500 mb-2",
            }
            { element }
        }
    }
}

#[component]
fn EditArea(h2text:&'static str,textarea:bool,value:String,run:EventHandler<String>) -> Element {
    let mut input_value = use_signal(|| value.clone());
    let is_modified = value != *input_value.read() && !input_value.read().is_empty();
    let handle_save = move || {
        if is_modified {
            run.call(input_value.read().clone());
        }
    };
    rsx! {
        h2 {
            class:"flex-shrink-0 select-none text-lg",
            "# {h2text}"
            if value != *input_value.read() {
                span {
                    class: "ml-1 text-sm text-yellow-500",
                    "未保存"
                }
            }
        }
        form {
            class:"flex flex-row p-1 gap-1",
            if textarea {
                textarea {
                    class:"w-full p-1 border-b-2 rounded-sm field-sizing-content",
                    value: "{input_value}",
                    oninput: move |event| {
                        input_value.set(event.value());
                    },
                    onkeydown: move |event| {
                        if event.key() == Key::Enter && event.modifiers().ctrl() {
                            handle_save();
                        }
                    }
                }
            } else {
                input {
                    class:"w-full p-1 border-b-2 rounded-sm",
                    r#type: "text",
                    value: "{input_value}",
                    oninput: move |event| {
                        input_value.set(event.value());
                    },
                    onkeydown: move |event| {
                        if event.key() == Key::Enter || (event.key() == Key::Enter && event.modifiers().ctrl()) {
                            handle_save();
                        }
                    }
                }
            }
            button {
                style:"background-color:var(--button-bg);color:var(--button-text);",
                class:"add-button px-2",
                disabled:!is_modified,
                onclick: move |_| handle_save(),
                "保存"
            }
        }
    }
}

#[component]
fn DeleteButton(run:EventHandler<String>) -> Element {
    let mut data_project = use_context::<Signal<ProjectState>>();
    let mut is_confirming = use_signal(|| false);
    rsx!{
        if *is_confirming.read() {
            span {
                class:"fixed top-0 left-0 w-full h-full bg-black/50 flex items-center justify-center",
                div {
                    style:"background-color:var(--window-bg);color:var(--window-text);",
                    class:"rounded p-4 shadow-lg flex flex-col items-center gap-4",
                    p { "削除するとシーンからも削除されます。" }
                    p { "本当に削除しますか？" }
                    div {
                        class:"flex gap-5",
                        button {
                            class:"select-none bg-red-500 hover:bg-red-600 text-white font-semibold p-2 w-[100] rounded-lg",
                            onclick: move |_| {
                                run.call(String::new());
                                use_navigator().push(Route::Main{});
                            },
                            "はい"
                        }
                        button {
                            class:"select-none bg-gray-500 hover:bg-gray-600 text-white font-semibold p-2 w-[100] rounded-lg",
                            onclick: move |_| {
                                is_confirming.set(false);
                            },
                            "いいえ"
                        }
                    }
                }
            }
        }
        button {
            class:"select-none cursor-pointer w-full bg-red-500 hover:bg-red-600 text-white font-semibold p-2 rounded-lg",
            onclick: move |_| {
                is_confirming.set(true);
            },
            "削除"
        }
    }
}