//! Tailwind class sets for the UI primitives, ported from sandbox-go-nuxtjs
//! (`web/app/utils/ui.ts`), which copied them from sandbox-rails-vuejs-inertia.
//! There is no tailwind-merge, so callers add only classes that do not conflict
//! with these (pick a variant or size instead of overriding).
//!
//! Tailwind scans this file, so every class must appear here as a full literal.

const BUTTON_BASE: &str = "inline-flex shrink-0 items-center rounded-lg border border-transparent \
    bg-clip-padding font-medium whitespace-nowrap transition-all outline-none select-none \
    focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 active:translate-y-px \
    disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0";

const FIELD: &str = "w-full min-w-0 rounded-lg border border-input bg-transparent px-2.5 text-sm font-normal \
    text-foreground transition-colors outline-none placeholder:text-muted-foreground \
    focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 \
    aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20";

const CARD: &str = "flex flex-col overflow-hidden bg-card text-sm text-card-foreground shadow-sm ring-1 ring-foreground/5";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    #[default]
    Default,
    Outline,
    Ghost,
    Destructive,
    DestructiveOutline,
}

impl ButtonVariant {
    fn classes(self) -> &'static str {
        match self {
            Self::Default => "bg-primary text-primary-foreground hover:bg-primary/80",
            Self::Outline => "border-border bg-background hover:bg-muted hover:text-foreground",
            Self::Ghost => "hover:bg-muted hover:text-foreground",
            Self::Destructive => {
                "bg-destructive/10 text-destructive hover:bg-destructive/20 \
                 focus-visible:border-destructive/40 focus-visible:ring-destructive/20"
            }
            Self::DestructiveOutline => {
                "border-border bg-background text-destructive hover:bg-destructive/10"
            }
        }
    }
}

/// Sizes also set the horizontal alignment, so `Menu` can left-align its content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonSize {
    #[default]
    Default,
    Form,
    Icon,
    Menu,
}

impl ButtonSize {
    fn classes(self) -> &'static str {
        match self {
            Self::Default => "h-8 justify-center gap-2 px-2.5 text-sm",
            Self::Form => "h-9 justify-center gap-2 px-3 text-xs",
            Self::Icon => "size-8 justify-center",
            Self::Menu => "h-7 w-full justify-start gap-2 px-2.5 text-xs",
        }
    }
}

pub fn button(variant: ButtonVariant, size: ButtonSize) -> String {
    join(&[BUTTON_BASE, variant.classes(), size.classes()])
}

pub fn field(extra: &str) -> String {
    join(&[FIELD, extra])
}

pub fn card(extra: &str) -> String {
    join(&[CARD, extra])
}

fn join(classes: &[&str]) -> String {
    classes
        .iter()
        .filter(|class| !class.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ")
}
