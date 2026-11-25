mod connection_status;

use crate::components::WTButton;
pub use connection_status::ConStatus;

use dioxus::prelude::*;

#[component]
pub fn ToolBox() -> Element {
    rsx! {
        div { class: "w-full sm:w-sm sm:h-dvh border-t-2 sm:border-t-0 sm:border-l-2 bg-nord-bg-700 overflow-scroll",
            div { class: "visi sm:block border-b-2",
                div { class: "m-4",
                    div { class: "text-2xl font-semibold leading-[1.20em]", "Team Webtoid" }
                    div { class: "pl-1 text-sm font-light text-nord-bg-200 mb-1.5",
                        "Yeah, we like rust..."
                    }
                    ConStatus { connected: false }
                }
            }
            div { class: "m-4",
                WTButton { "Stop" }
            }

        }
    }
}
