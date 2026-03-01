use dioxus::prelude::*;
use std::path::PathBuf;
use crate::model::ApplicationConfig;
use buriki_system::model::{ProjectState,ScriptLine,KindScriptLine,Chapter,Character};
use crate::model::ApplicationState;

// 切り替えタブ //

#[component]
pub fn ScriptLineTab() -> Element {
    let data_config = use_context::<Signal<ApplicationConfig>>();
    rsx! {
        article {
            class:"flex block border-b-2 border-blue-500",
            TabButton {
                entrystring: "台詞",
                entry_kinds: KindScriptLine::Dialogue,
                show_tab: data_config.read().tab.show_dialogue_tab,
            }
            TabButton {
                entrystring: "語り部",
                entry_kinds: KindScriptLine::Narration,
                show_tab: data_config.read().tab.show_narration_tab,
            }
            TabButton {
                entrystring: "ト書き",
                entry_kinds: KindScriptLine::StageDirection,
                show_tab: data_config.read().tab.show_stagedirection_tab,
            }
            TabButton {
                entrystring: "BGM",
                entry_kinds: KindScriptLine::Bgm,
                show_tab: data_config.read().tab.show_bgm_tab,
            }
            TabButton {
                entrystring: "SE",
                entry_kinds: KindScriptLine::Se,
                show_tab: data_config.read().tab.show_soundeffect_tab,
            }
            TabButton {
                entrystring: "シーン",
                entry_kinds: KindScriptLine::Chapter,
                show_tab: data_config.read().tab.show_chapter_tab,
            }
        }
    }
}
#[component]
fn TabButton(entrystring:&'static str, entry_kinds:KindScriptLine, show_tab:bool) -> Element {
    let mut data_application = use_context::<Signal<ApplicationState>>();
    rsx!{
        if show_tab {
            button {
                tabindex:-1,
                class:format!("px-7 block {} hover:text-blue-500",
                    if data_application.read().now_tab == entry_kinds {
                        "text-blue-500 font-bold border-blue-500"
                    } else {
                        ""
                    }
                ),
                onclick: move |_| data_application.write().change_tab(entry_kinds),
                "{entrystring}"
            }
        }
    }
}

// 入力フォーム //

/// 台詞入力フォーム
#[component]
pub fn FormDialogue() -> Element {
    let data_config = use_context::<Signal<ApplicationConfig>>();
    let mut data_project = use_context::<Signal<ProjectState>>();
    let mut data_application = use_context::<Signal<ApplicationState>>();
    let mut character_name = use_signal(|| String::new());
    let mut content = use_signal(|| String::new());

    let is_disabled = character_name().is_empty() || content().is_empty() ||
        (!data_config.read().writing.auto_add_character &&
         data_project.read().get_id_by_character(&character_name()).is_none());

    rsx! {
        CommonInputForm {
            placeholder: "内容を入力",
            content: content,
            is_disabled: is_disabled,
            on_submit: move |val: String| {
                if character_name.is_empty() || content.is_empty() {
                    return;
                }
                if data_config.read().writing.auto_add_character {
                    data_project.write().add_character(Character::new(character_name()));
                }
                let id = data_project.read().get_id_by_character(&character_name());
                if let Some(id) = id {
                    data_project.write().add_line(ScriptLine::new_dialogue(id,&content()));
                    content.set(String::new());
                }
            },
            // キャラクター選択ドロップダウン（独自要素）
            input {
                style: "color:var(--window-text);",
                class: "p-2 border border-gray-500 rounded resize-none",
                placeholder: "キャラクターを追加",
                required: true,
                r#type: "text",
                value: "{character_name}",
                list: "character-list",
                onfocus: move |_| {
                    data_application.write().set_is_inputting(true);
                },
                onfocusout: move |_| {
                    data_application.write().set_is_inputting(false);
                },
                oncompositionstart: move |_| {
                    data_application.write().set_is_ime(true);
                },
                oncompositionend: move |_| {
                    data_application.write().set_is_ime(false);
                },
                oninput: move |event| {
                    if !data_application.read().is_ime {
                        character_name.set(event.value());
                    }
                },
                onkeydown: move |event| {
                    if event.key() == Key::Escape {
                        character_name.set(String::new());
                    }
                },
                datalist {
                    id: "character-list",
                    for character in data_project.read().iter_characters() {
                        option {
                            value: "{character.name}",
                            "{character.name}"
                        }
                    }
                }
            }
        }
    }
}

/// チャプター入力フォーム
#[component]
pub fn FormChapter() -> Element {
    let data_config = use_context::<Signal<ApplicationConfig>>();
    let mut data_project = use_context::<Signal<ProjectState>>();
    let mut data_application = use_context::<Signal<ApplicationState>>();
    let mut title = use_signal(|| String::new());

    let is_disabled = title().is_empty() ||
        (!data_config.read().writing.auto_add_chapter &&
         data_project.read().get_id_by_chapter(&title()).is_none());

    rsx! {
        CommonInputForm {
            placeholder: "シーンを追加",
            content: title,
            is_disabled: is_disabled,
            on_submit: move |val: String| {
                if title().is_empty() {
                    return;
                }
                if data_config.read().writing.auto_add_chapter {
                    data_project.write().add_chapter(Chapter::new(title()));
                }
                let id = data_project.read().get_id_by_chapter(&title());
                if let Some(id) = id {
                    data_project.write().add_line(ScriptLine::new_chapter(&id));
                    title.set(String::new());
                }
            },
            // シーン選択ドロップダウン（独自要素）
            datalist {
                id: "chapter-list",
                for chapter in data_project.read().iter_chapters() {
                    option {
                        value: "{chapter.title}",
                        "{chapter.title}"
                    }
                }
            }
        }
    }
}

/// ナレーション入力フォーム
#[component]
pub fn FormNarration() -> Element {
    let mut data_project = use_context::<Signal<ProjectState>>();
    let mut content = use_signal(|| String::new());
    rsx! {
        CommonInputForm {
            placeholder: "内容を入力",
            content: content,
            is_disabled: content().is_empty(),
            on_submit: move |val: String| {
                data_project.write().add_line(ScriptLine::new_stage(true, &val));
                content.set(String::new());
            }
        }
    }
}

/// ト書き入力フォーム
#[component]
pub fn FormStageDirection() -> Element {
    let mut data_project = use_context::<Signal<ProjectState>>();
    let mut content = use_signal(|| String::new());

    rsx! {
        CommonInputForm {
            placeholder: "内容を入力",
            content: content,
            is_disabled: content().is_empty(),
            on_submit: move |val: String| {
                data_project.write().add_line(ScriptLine::new_stage(false, &val));
                content.set(String::new());
            }
        }
    }
}

/// BGM入力フォーム
#[component]
pub fn FormBgm() -> Element {
    let mut data_project = use_context::<Signal<ProjectState>>();
    let mut data_application = use_context::<Signal<ApplicationState>>();
    let mut file_path = use_signal(|| PathBuf::new());
    let mut content = use_signal(|| String::new());

    rsx! {
        CommonInputForm {
            placeholder: "説明を入力（任意）",
            content: content,
            is_disabled: file_path().as_os_str().is_empty() || content().is_empty(),
            on_submit: move |val: String| {
                data_project.write().add_line(ScriptLine::new_sound(true, file_path().clone(), &val));
                content.set(String::new());
            },
            // ファイル選択（独自要素）
            input {
                style: "color:var(--window-text);",
                class: "w-full p-2 border border-gray-500 rounded resize-none",
                required: true,
                r#type: "file",
                accept: "audio/*",
                onchange: move |event| {
                    if let Some(file) = event.files().get(0) {
                        file_path.set(file.path());
                    }
                },
            }
        }
    }
}

/// SE入力フォーム
#[component]
pub fn FormSe() -> Element {
    let mut data_project = use_context::<Signal<ProjectState>>();
    let mut file_path = use_signal(|| PathBuf::new());
    let mut content = use_signal(|| String::new());

    rsx! {
        CommonInputForm {
            placeholder: "説明を入力（任意）",
            content: content,
            is_disabled: file_path().as_os_str().is_empty() || content().is_empty(),
            on_submit: move |val: String| {
                data_project.write().add_line(ScriptLine::new_sound(false, file_path().clone(), &val));
                content.set(String::new());
            },
            // ファイル選択（独自要素）
            input {
                style: "color:var(--window-text);",
                class: "w-full p-2 border border-gray-500 rounded resize-none",
                required: true,
                r#type: "file",
                accept: "audio/*",
                onchange: move |event| {
                    if let Some(file) = event.files().get(0) {
                        file_path.set(file.path());
                    }
                },
            }
        }
    }
}

/// 共通入力フォームコンポーネント
#[component]
pub fn CommonInputForm(
    placeholder:&'static str,
    content: Signal<String>,
    on_submit: Callback<String>,
    is_disabled: bool,
    children: Element,
) -> Element {
    let mut data_application = use_context::<Signal<ApplicationState>>();

    rsx! {
        form {
            class: "flex p-2 gap-2",
            // 独自要素をここに挿入
            {children}
            // 共通の内容入力エリア
            input {
                style: "color:var(--window-text);",
                class: "w-full p-2 border border-gray-500 rounded resize-none",
                required: true,
                r#type: "text",
                placeholder: "{placeholder}",
                value: "{content}",
                onfocus: move |_| {
                    data_application.write().set_is_inputting(true);
                },
                onfocusout: move |_| {
                    data_application.write().set_is_inputting(false);
                },
                oncompositionstart: move |_| {
                    data_application.write().set_is_ime(true);
                },
                oncompositionend: move |event| {
                    data_application.write().set_is_ime(false);
                    // BUG: Dioxus0.7.3はIME確定後の値が反映されないため、ここで直接値を更新する
                    // URL: https://github.com/DioxusLabs/dioxus/issues/5246
                    content.push_str(&event.data.data());
                },
                oninput: move |event| {
                    if !data_application.read().is_ime {
                        content.set(event.value());
                    }
                },
                onkeydown: move |event| {
                    if event.key() == Key::Enter {
                        event.prevent_default();
                        if !content().is_empty() && !is_disabled {
                            on_submit.call(content());
                        }
                    } else if event.key() == Key::Escape {
                        content.set(String::new());
                    }
                }
            }
            // 追加ボタン
            button {
                style:"background-color:var(--button-bg);color:var(--button-text);",
                class: "font-bold px-4",
                type: "submit",
                disabled: is_disabled,
                onclick: move |_| {
                    on_submit.call(content());
                },
                "追加"
            }
        }
    }
}