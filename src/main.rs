use buriki_system::model::ProjectState;
mod gui;
use crate::gui::Route;
use crate::gui::build_menu;
mod model;
use crate::model::{ApplicationState,ApplicationConfig};

use dioxus::prelude::*;
use dioxus_desktop::{WindowBuilder};

#[cfg(feature = "desktop")]
fn main() {
    dioxus::LaunchBuilder::new().with_cfg(desktop! {
        dioxus::desktop::Config::new().with_window(
            WindowBuilder::new()
                .with_title("ブリキアクター v0.0.0")
                .with_resizable(true)
            )
            .with_menu(build_menu())
    }).launch(App);
}

// We can import assets in dioxus with the `asset!` macro. This macro takes a path to an asset relative to the crate root.
// The macro returns an `Asset` type that will display as the path to the asset in the browser or a local path in desktop bundles.
// The asset macro also minifies some assets like CSS and JS to make bundled smaller
const FAVICON: Asset = asset!("/assets/favicon.ico");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");
const MAIN_CSS: Asset = asset!("/assets/css/main.css");
const COLORSCHEME_CSS: Asset = asset!("/assets/css/colorscheme.css");

#[component]
pub fn App() -> Element {
    let _data_config_ = use_context_provider(|| Signal::new(ApplicationConfig::new()));
    let _data_project_ = use_context_provider(|| Signal::new(ProjectState::number_sample()));
    let _data_application_ = use_context_provider(|| Signal::new(ApplicationState::new()));
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: COLORSCHEME_CSS }
        Router::<Route>{}
    }
}
