//! The few lucide icons the UI uses, inlined as SVG (https://lucide.dev, ISC license).

use dioxus::prelude::*;

#[component]
fn Icon(size: u32, #[props(default = 2)] stroke_width: u32, children: Element) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "{size}",
            height: "{size}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "{stroke_width}",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            {children}
        }
    }
}

#[component]
pub fn Check(size: u32, #[props(default = 2)] stroke_width: u32) -> Element {
    rsx! {
        Icon { size, stroke_width,
            path { d: "M20 6 9 17l-5-5" }
        }
    }
}

#[component]
pub fn ListTodo(size: u32) -> Element {
    rsx! {
        Icon { size,
            rect {
                x: "3",
                y: "5",
                width: "6",
                height: "6",
                rx: "1",
            }
            path { d: "m3 17 2 2 4-4" }
            path { d: "M13 6h8" }
            path { d: "M13 12h8" }
            path { d: "M13 18h8" }
        }
    }
}
