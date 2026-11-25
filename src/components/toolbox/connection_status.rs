use dioxus::prelude::*;
use dioxus_free_icons::icons::bs_icons::BsBroadcastPin;

#[component]
pub fn ConStatus(connected: Option<bool>) -> Element {
    let connected = connected.unwrap_or(false);

    rsx! {
        div {
            div { class: "flex justify-start items-center",
                if connected {
                    dioxus_free_icons::Icon {
                        width: 30,
                        height: 30,
                        icon: BsBroadcastPin,
                        class: "mx-[0.2em] inline p-1 text-green-300",
                    }
                    "Robot connected"
                } else {
                    dioxus_free_icons::Icon {
                        width: 30,
                        height: 30,
                        icon: BsBroadcastPin,
                        class: "mx-[0.2em] inline p-1 text-nord-yellow-300",
                    }
                    "Robot disconnected"
                }
            }
        }
    }
}
