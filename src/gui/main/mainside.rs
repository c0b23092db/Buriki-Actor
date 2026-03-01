use dioxus::prelude::*;
use buriki_system::model::{ProjectState,KindScriptLine};
use crate::gui::main::component_scriptline::{BlockDialogue,BlockNarration,BlockStageDirection,BlockChapter,BlockBGM,BlockSE,ErrorBlock};
use crate::gui::main::component_tab::{ScriptLineTab,FormDialogue,FormChapter,FormNarration,FormStageDirection,FormBgm,FormSe};

#[component]
pub fn ScriptLineView() -> Element {
    let data_project = use_context::<Signal<ProjectState>>();
    let mut drag_from_index = use_context_provider(|| Signal::new(None::<usize>));
    rsx! {
        article {
            id: "scriptline-view",
            style:"background-color:var(--scriptline-window-bg);",
            class:"overflow-y-auto h-dvh flex flex-col gap-1 p-1",
            for index in 0..data_project.read().lines_len() {
                match data_project.read().script_line_type(index)
                {
                    KindScriptLine::Dialogue => rsx! { BlockDialogue { index } },
                    KindScriptLine::Narration => rsx! { BlockNarration { index } },
                    KindScriptLine::StageDirection => rsx! { BlockStageDirection { index } },
                    KindScriptLine::Chapter => rsx! { BlockChapter { index } },
                    KindScriptLine::Bgm => rsx! { BlockBGM { index } },
                    KindScriptLine::Se => rsx! { BlockSE { index } },
                    _ => rsx! {ErrorBlock {
                            index:index,
                            message:"Unsupported line type",
                        }
                    },
                }
            }
        }
    }
}

#[component]
pub fn ScriptLineForm(now_tab:KindScriptLine) -> Element {
    rsx! {
        article {
            class:"flex flex-col",
            ScriptLineTab{}
            match now_tab {
                KindScriptLine::Dialogue => rsx! { FormDialogue{} },
                KindScriptLine::Narration => rsx! { FormNarration{} },
                KindScriptLine::StageDirection => rsx! { FormStageDirection{} },
                KindScriptLine::Chapter => rsx! { FormChapter {} },
                KindScriptLine::Bgm => rsx! { FormBgm {} },
                KindScriptLine::Se => rsx! { FormSe {} },
                _ => rsx! { div { "{now_tab} Entry Form" } },
            }
        }
    }
}