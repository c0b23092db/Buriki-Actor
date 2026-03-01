use dioxus::prelude::*;
use uuid::Uuid;
use crate::model::ApplicationConfig;
use buriki_system::model::ProjectState;
use crate::model::ApplicationState;

/// エラーブロック
#[component]
pub fn ErrorBlock(index:usize,message:&'static str) -> Element {
    rsx!{
        BlockScriptLine {
            index,
            content:rsx!{
                p {
                    style:"background-color:var(--none-bg);color:var(--none-text);",
                    class: "p-1 w-full border-b-2 rounded",
                    tabindex:-1,
                    "Error: {message}"
                }
            }
        }
    }
}

/// セリフブロック
#[component]
pub fn BlockDialogue(index:usize) -> Element {
    let mut data_project = use_context::<Signal<ProjectState>>();
    let mut data_application = use_context::<Signal<ApplicationState>>();
    let current_name = match data_project.read().get_character_by_id(data_project.read().data.lines.lines[index].get_id()) {
        Some(character) => character.name.clone(),
        None => return rsx! { ErrorBlock
            {
                index,
                message:"Character not found"
            }
        }
    };
    let current_content = data_project.read().data.lines.lines[index].get_content();
    rsx!{
        BlockScriptLine {
            index:index,
            content:rsx! {
                // 名前変更 //
                select {
                    style:"background-color:var(--dialogue-bg);color:var(--dialogue-text);",
                    class: "w-30 p-1 border-b-2 rounded truncate",
                    value:"{current_name}",
                    onchange: move |event| {
                        let new_id = Uuid::parse_str(&event.value()).unwrap_or(Uuid::nil());
                        data_project.write().edit_script_line_id(index, new_id);
                    },
                    for character in data_project.read().iter_characters() {
                        option {
                            value: "{character.id}",
                            selected: if character.name == current_name { true } else { false },
                            "{character.name}"
                        }
                    }
                }
                BlockInput {
                    current_content:current_content,
                    run: move |value| {
                        data_project.write().edit_script_line_content(index, value);
                    }
                }
            }
        }
    }
}

/// 章タイトルブロック
#[component]
pub fn BlockChapter(index: usize) -> Element {
    let mut data_project = use_context::<Signal<ProjectState>>();
    let uuid = data_project.read().data.lines.lines[index].get_id();
    let current_name = match data_project.read().get_chapter_by_id(uuid) {
        Some(chapter) => chapter.title.clone(),
        None => return rsx! { ErrorBlock
            {
                index,
                message: "Chapter not found"
            }
        }
    };
    let current_content = data_project.read().get_chapter_by_id(uuid)
        .map(|c| c.simple_description.clone())
        .unwrap_or_default();

    rsx!{
        BlockScriptLine {
            index,
            content:rsx! {
                KindLabel{label:"📜チャプター",color:"chapter"}
                // 名前変更 //
                select {
                    style:"color:var(--window-text)",
                    class: "w-full p-1 border-b-2 rounded",
                    value:"{current_name}",
                    onchange: move |event| {
                        let new_id = Uuid::parse_str(&event.value()).unwrap_or(Uuid::nil());
                        data_project.write().edit_script_line_id(index, new_id);
                    },
                    for chapter in data_project.read().iter_chapters() {
                        option {
                            value: "{chapter.id}",
                            selected: chapter.id == uuid,
                            "{chapter.title}"
                        }
                    }
                }
            }
        }
    }
}

/// ナレーションブロック
#[component]
pub fn BlockNarration(index:usize) -> Element {
    let mut data_project = use_context::<Signal<ProjectState>>();
    rsx!{
        BlockScriptLine {
            index:index,
            content:rsx! {
                KindLabel{label:"🎤ナレーション",color:"narration"}
                BlockInput {
                    current_content:data_project.read().data.lines.lines[index].get_content(),
                    run: move |value| {
                        data_project.write().edit_script_line_content(index, value);
                    }
                }
            }
        }
    }
}

/// ト書きブロック
#[component]
pub fn BlockStageDirection(index:usize) -> Element {
    let mut data_project = use_context::<Signal<ProjectState>>();
    rsx!{
        BlockScriptLine {
            index:index,
            content:rsx! {
                KindLabel{label:"🖋️ト書き",color:"stage-direction"}
                BlockInput {
                    current_content:data_project.read().data.lines.lines[index].get_content(),
                    run: move |value| {
                        data_project.write().edit_script_line_content(index, value);
                    }
                }
            }
        }
    }
}

/// BGMブロック
#[component]
pub fn BlockBGM(index:usize) -> Element {
    let mut data_project = use_context::<Signal<ProjectState>>();
    let file_name = data_project.read().data.lines.lines[index].get_pathbuf().file_name()
        .and_then(|os_str| os_str.to_str().map(|s| s.to_string()))
        .unwrap_or_else(|| "No file".to_string());
    rsx!{
        BlockScriptLine {
            index:index,
            content:rsx! {
                KindLabel{label:"🎵BGM",color:"bgm"}
                // <input type="file">を使ってファイル選択を実装しようとしたが、HTML5ではスタイリングが非常に難しいため実装しない。
                // input { // ファイル選択ボタン //
                //     class:"w-10 rounded border-b-2 relative",
                //     r#type:"file",
                //     accept:"audio/*",
                //     hidden: true,
                //     onchange: move |event| {
                //         if let Some(file) = event.files().get(0) {
                //             data_project.write().edit_script_line_pathbuf(index, file.path());
                //         }
                //     },
                //     p {
                //         style:"color:var(--window-text)",
                //         class:"w-10 rounded border-b-2 text-center",
                //         tabindex: -1,
                //         "📁"
                //     }
                // }
                p {
                    style:"color:var(--window-text)",
                    class:"w-30 flex-auto rounded border-b-2 truncate",
                    "{file_name}"
                }
                BlockInput {
                    current_content:data_project.read().data.lines.lines[index].get_content(),
                    run:move|value| data_project.write().edit_script_line_content(index, value),
                }
            }
        }
    }
}

/// SEブロック
#[component]
pub fn BlockSE(index:usize) -> Element {
    let mut data_project = use_context::<Signal<ProjectState>>();
    let file_name = data_project.read().data.lines.lines[index].get_pathbuf().file_name()
        .and_then(|os_str| os_str.to_str().map(|s| s.to_string()))
        .unwrap_or_else(|| "No file".to_string());
    rsx!{
        BlockScriptLine {
            index:index,
            content:rsx! {
                KindLabel{label:"🔊SE",color:"se"}
                p {
                    style:"color:var(--window-text)",
                    class:"w-30 flex-auto rounded border-b-2 truncate",
                    "{file_name}"
                }
                BlockInput {
                    current_content:data_project.read().data.lines.lines[index].get_content(),
                    run:move|value| data_project.write().edit_script_line_content(index, value),
                }
            }
        }
    }
}

#[component]
fn KindLabel(label:&'static str,color:&'static str) -> Element {
    rsx!{
        p {
            style:"background-color:var(--{color}-bg);color:var(--{color}-text);",
            class: "p-1 rounded flex-shrink-0 ",
            tabindex: -1,
            "{label}"
        }
    }
}

#[component]
/// 汎用的なスクリプト行ブロックコンポーネント
fn BlockScriptLine(index:usize,content:Element) -> Element {
    let config = use_context::<Signal<ApplicationConfig>>();
    let mut data_project = use_context::<Signal<ProjectState>>();
    let mut drag_from_index = use_context::<Signal<Option<usize>>>();
    let mut is_drag_over = use_signal(|| false);
    rsx!{
        section {
            id: "scriptline-{index}",
            style:"background-color:var(--window-bg);",
            class:format!(
                "flex items-center gap-2 p-2 shadow-md rounded transition-all {} {}",
                if let Some(from_index) = *drag_from_index.read() && from_index == index
                    { "opacity-50" } else { "opacity-100" },
                if *is_drag_over.read() { "shadow-lg bg-blue-100 border-2 border-blue-500" } else { "" }
            ),
            /* ！残念、Dioxusは公式でDragAndDropの機能を提供していない！ */
            onmouseover: move |_| {
                if drag_from_index.read().is_some(){
                    is_drag_over.set(true);
                }
            },
            onmouseout: move |_| {
                is_drag_over.set(false);
            },
            // マウスアップでドロップ確定 //
            onmouseup: move |_| {
                if let Some(from_index) = *drag_from_index.read() {
                    if from_index != index {
                        data_project.write().move_line(from_index, index);
                    }
                }
                drag_from_index.set(None);
                is_drag_over.set(false);
            },
            // ハンドルボタン //
            div {
                style:"color:var(--window-text)",
                class: "select-none cursor-move p-1 rounded",
                tabindex: -1,
                onmousedown: move |_| {
                    drag_from_index.set(Some(index));
                    is_drag_over.set(true);
                },
                "☰"
            }
            // 行番号表示 //
            if config.read().view.show_line_numbers {
                div {
                    class: format!("text-center {} select-none",
                        if *is_drag_over.read() { "text-blue-500" } else { "text-gray-500" }
                    ),
                    "{index + 1}"
                }
            }
            { content }
            // 削除ボタン //
            button {
                style:"background-color:var(--removebutton-bg)",
                class: "p-1 rounded transition-colors",
                tabindex: -1,
                onclick: move |_| {
                    data_project.write().remove_line(index);
                },
                "🗑️"
            }
        }
    }
}

/// コンテンツ入力用の汎用コンポーネント
#[component]
fn BlockInput(current_content:String,run:EventHandler<String>) -> Element {
    let mut data_application = use_context::<Signal<ApplicationState>>();
    rsx!{
        input {
            style:"color:var(--window-text)",
            class:"rounded flex-auto border-b-2 ",
            value:"{current_content}",
            r#type:"text",
            onfocus: move |_| {
                data_application.write().set_is_inputting(true);
            },
            onfocusout: move |_| {
                data_application.write().set_is_inputting(false);
            },
            oncompositionstart:move|_| {
                data_application.write().set_is_ime(true);
            },
            oncompositionend:move|_| {
                data_application.write().set_is_ime(false);
            },
            onchange: move |event| {
                if !data_application.read().is_ime {
                    run.call(event.value().clone());
                }
            },
        }
    }
}