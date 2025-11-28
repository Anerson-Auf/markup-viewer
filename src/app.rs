#![allow(non_snake_case)]

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

static CSS: Asset = asset!("/assets/styles.css");
static TAURI_ICON: Asset = asset!("/assets/tauri.svg");
static DIOXUS_ICON: Asset = asset!("/assets/dioxus.png");

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;
}

#[derive(Serialize, Deserialize)]
struct MarkupArgs<'a> {
    text: &'a str,
}

pub fn App() -> Element {
    let mut text = use_signal(|| String::new());
    let mut markup_msg = use_signal(|| String::new());

    let markup = move |_: FormEvent| async move {
        if text.read().is_empty() {
            return;
        }

        let text = text.read();
        let args = serde_wasm_bindgen::to_value(&MarkupArgs { text: &*text }).unwrap();
        // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
        let new_msg = invoke("markup", args).await.as_string().unwrap();
        markup_msg.set(new_msg);
    };

    rsx! {
        link { rel: "stylesheet", href: CSS }
        main {
            class: "container",
            div {
                class: "input-section",
                form {
                    class: "row",
                    onsubmit: markup,
                    textarea {
                        id: "greet-input",
                        placeholder: "Enter text to markup...",
                        value: "{text}",
                        oninput: move |event| text.set(event.value())
                    }
                    button { r#type: "submit", "Mark" }
                }
            }
            div {
                class: "output-section",
                div {
                    class: "markdown-body",
                    dangerous_inner_html: "{markup_msg}"
                }
            }
        }
    }
}