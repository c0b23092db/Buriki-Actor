use dioxus::prelude::*;
use crate::Route;

#[component]
pub fn DebugPage() -> Element {
    rsx! {
        div {
            h1 { "This is Debug Page!" }
            Link { to: Route::Main { },"Go Home"}
            p { }
        }
    }
}
