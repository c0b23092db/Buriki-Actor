use dioxus::prelude::*;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[route("/")]
    Main {},
    #[layout(MainLayout)]
        #[route("/EditScenario")]
        EditScenario { },
        #[route("/EditCharacter/:id")]
        EditCharacter { id:String },
        #[route("/EditChapter/:id")]
        EditChapter { id:String },
    #[end_layout]
    #[route("/config")]
    ConfigPage {},
    #[route("/debug")]
    DebugPage {},
}

mod menubar;
pub use menubar::build_menu;
pub use menubar::{MENU_NEW, MENU_OPEN, MENU_SAVE, MENU_SAVE_AS};

mod main;
pub use main::Main;
pub use main::MainLayout;
pub use main::{EditScenario,EditCharacter,EditChapter};

mod config;
pub use config::ConfigPage;

mod debug;
pub use debug::DebugPage;
