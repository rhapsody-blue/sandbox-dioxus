use dioxus::prelude::*;

use crate::components::confirm::{ConfirmDialog, use_confirm_provider};
use crate::components::icons::{Check, ListTodo};
use crate::routes::Route;

/// Sidebar layout (a top bar on narrow screens), ported from sandbox-go-nuxtjs
/// (`layouts/default.vue`). It also hosts the one confirmation dialog.
#[component]
pub fn AppLayout() -> Element {
    use_confirm_provider();
    rsx! {
        div { class: "min-h-screen",
            aside { class: "relative border-b bg-sidebar px-4 py-3 md:fixed md:inset-y-0 md:left-0 md:w-56 md:border-r md:border-b-0 md:p-5",
                Link {
                    to: Route::TaskList {},
                    class: "inline-flex items-center gap-2.5 text-lg font-bold tracking-tight text-foreground",
                    span { class: "grid size-7 place-items-center rounded-lg bg-brand text-brand-foreground",
                        Check { size: 18, stroke_width: 3 }
                    }
                    span { "Task Manager" }
                }
                nav { class: "mt-8 max-md:absolute max-md:top-2.5 max-md:right-4 max-md:mt-0",
                    Link {
                        to: Route::TaskList {},
                        class: "inline-flex items-center gap-2 rounded-md px-2.5 py-2 text-sm font-medium text-secondary-foreground hover:bg-secondary",
                        ListTodo { size: 17 }
                        "Tasks"
                    }
                }
            }
            main { class: "min-h-screen md:ml-56", Outlet::<Route> {} }
            ConfirmDialog {}
        }
    }
}
