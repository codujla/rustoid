use dioxus::prelude::*;

use views::DefaultView;

mod components;
mod game;
mod views;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/styling/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut is_mounted = use_signal(|| true);

    use_effect(move || is_mounted.set(true));

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Style { href: MAIN_CSS }
        document::Style { href: TAILWIND_CSS }

        if is_mounted() {
            DefaultView {}
        }
    }
}
