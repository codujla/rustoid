use dioxus::prelude::*;

#[component]
pub fn WTButton(children: Element) -> Element {
    rsx! {
        button { class: "px-4 py-2 bg-nord-red-400 hover:bg-nord-red-300 active:bg-nord-red-200 inline",
            {children}
        }
    }
}
