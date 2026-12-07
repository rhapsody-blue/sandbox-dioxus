use tracing_subscriber::{EnvFilter, fmt, prelude::*};

const SERVICE: &str = "sandbox-dioxus-api";

/// Installs a JSON subscriber that writes one line per event to stdout.
///
/// Used when the API runs on its own (`main.rs`). Inside the web server the
/// Dioxus server installs its own logger first, so `web` does not call this.
///
/// `level` accepts an `EnvFilter` directive such as `info` or `api=debug,info`.
pub fn init(level: &str) {
    let filter = EnvFilter::try_new(level).unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::registry()
        .with(filter)
        .with(
            fmt::layer()
                .json()
                .flatten_event(true)
                .with_current_span(true)
                .with_span_list(false),
        )
        .init();
    tracing::info!(message = "logging.initialized", service = SERVICE);
}
