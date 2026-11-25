use dioxus::prelude::*;

use crate::components::{ToolBox, Viewport};

#[component]
pub fn DefaultView() -> Element {
    rsx! {
        div { class: "sm:h-dvh w-full flex flex-col sm:flex-row",

            div { class: "h-[66.7dvw] sm:h-auto sm:grow bg-nord-bg-800 flex items-stretch justify-stretch overflow-hidden",
                Viewport {}
            }

            ToolBox {}
        }
    }
}
