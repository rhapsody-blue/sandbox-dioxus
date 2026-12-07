//! The few lucide icons the UI uses, inlined as SVG (https://lucide.dev, ISC license).

use dioxus::prelude::*;

#[component]
fn Icon(
    size: u32,
    #[props(default = 2)] stroke_width: u32,
    #[props(default)] class: String,
    children: Element,
) -> Element {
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
            class: (!class.is_empty()).then_some(class),
            "aria-hidden": "true",
            {children}
        }
    }
}

#[component]
pub fn ArrowLeft(size: u32) -> Element {
    rsx! {
        Icon { size,
            path { d: "m12 19-7-7 7-7" }
            path { d: "M19 12H5" }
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
pub fn ChevronDown(size: u32, #[props(default)] class: String) -> Element {
    rsx! {
        Icon { size, class,
            path { d: "m6 9 6 6 6-6" }
        }
    }
}

#[component]
pub fn CircleAlert(size: u32, #[props(default)] class: String) -> Element {
    rsx! {
        Icon { size, class,
            circle { cx: "12", cy: "12", r: "10" }
            line {
                x1: "12",
                x2: "12",
                y1: "8",
                y2: "12",
            }
            line {
                x1: "12",
                x2: "12.01",
                y1: "16",
                y2: "16",
            }
        }
    }
}

#[component]
pub fn ListTodo(size: u32, #[props(default)] class: String) -> Element {
    rsx! {
        Icon { size, class,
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

#[component]
pub fn Plus(size: u32) -> Element {
    rsx! {
        Icon { size,
            path { d: "M5 12h14" }
            path { d: "M12 5v14" }
        }
    }
}

#[component]
pub fn Trash(size: u32) -> Element {
    rsx! {
        Icon { size,
            path { d: "M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" }
            path { d: "M3 6h18" }
            path { d: "M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" }
        }
    }
}
