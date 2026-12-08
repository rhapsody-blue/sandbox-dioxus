# packages/mobile: the iOS app (set aside)

There is no crate here yet. This sandbox started as a web **and iOS** app built from one Dioxus workspace. The iOS build was tried in Phase 0 and dropped: with the current versions, the app builds but crashes as soon as it launches. This file records what happened, why, what the options are, and what else came up, so the iOS app can be picked up again here. The rest of the repository (the web app) is described in the root [AGENTS.md](../../AGENTS.md).

Until the blocker below is gone:

- Do not add a `mobile` crate or iOS targets to the workspace, `Makefile`, or `compose.yaml`.
- Keep `ui`, `client`, and `shared` free of web-only APIs where a native alternative is cheap, so they stay usable from a future `mobile` crate.

The problems below describe the state on the date below. When `packages/mobile` is worked on next and a problem turns out to be solved (for example, a stable Dioxus release launches on the current iOS SDK), delete or update what this file says about it; no need to keep it for history. The Git history keeps the original.

Written on 2026-12-07. Versions at the time:

| Component | Version |
| --- | --- |
| Dioxus (crates) | 0.7.10 (latest stable) |
| dx (`dioxus-cli`) | 0.7.11 for the iOS attempt (the workspace pins 0.7.10, see below) |
| tao / wry (pulled in by `dioxus-desktop`, which Dioxus mobile uses) | tao 0.34.8 / wry 0.53.5 |
| Rust | 1.100.1 |
| Xcode | 27.2 (27B52) |
| Simulator | iPhone 17, iOS 27.2 runtime (24B8117) |
| Host | macOS 27.2.1 on Apple silicon |

## Picking it up again

1. Check whether a stable Dioxus release depends on tao 0.37 or newer (`cargo info dioxus-desktop`) and whether its docs or dx handle `UIApplicationSceneManifest`.
2. Install Rust, the `aarch64-apple-ios-sim` target, and dx (same version as the crates) on the host. Keep the web app in Docker.
3. Add the crate in this directory and to the workspace members: it depends on `client`, `ui`, and `dioxus` with features `router` and `mobile` (default feature `mobile = ["dioxus/mobile"]`). `main.rs` provides an `ApiClient` with a build-time base URL (for example `option_env!("API_BASE_URL")`, defaulting to `http://127.0.0.1:3008`) and renders `ui::App`. Its own `tailwind.css` imports `../ui/assets/theme.css` and scans `../ui/src`. `Dioxus.toml` sets `[bundle] identifier` and, if needed, `ios_info_plist`.
4. With `docker compose up web` running, boot a simulator and run `dx serve --package mobile --platform ios` on the host.
5. Check, in this order: the app launches; it reaches `/api/health`; Tailwind styles apply; the `<dialog>` confirmation opens through `document::eval`; safe areas and input zoom; VoiceOver reads the labels.
6. Then rewrite this file into working instructions for the crate, and update the root AGENTS.md and README.

## Pitfalls met on the way

These do not block iOS on their own, but each cost time:

- **The iOS build cannot run in Docker.** It needs Xcode on the macOS host, so Rust, the `aarch64-apple-ios-sim` target, and dx have to be installed on the host. That is why the toolchain briefly lived on the host (Homebrew `rustup`, which is keg-only, so its `bin` and `~/.cargo/bin` must be added to `PATH`). With iOS dropped, everything moved back into Docker.
- **Building dx on macOS needs OpenSSL.** `cargo install dioxus-cli` failed in `openssl-sys` until Homebrew's `openssl@3` was installed and `OPENSSL_DIR=$(brew --prefix openssl@3)` was set. (The Debian-based Docker image already has it.)
- **dx and the crates must be the same version.** dx 0.7.11 with the 0.7.10 crates prints "dx and dioxus versions are incompatible" as an error on every run, although it still works. The latest stable crates were 0.7.10, so dx is pinned to 0.7.10.
- **`dx serve --device <name>` means a physical device.** With a simulator's name it tried to code-sign ("Failed to find Apple Development in `security find-identity -v -p codesigning`") and installed the `aarch64-apple-ios` target. For the simulator, omit `--device`: dx uses the booted simulator.
- **The home screen name came from the crate name** ("Mobile"), not from `[application] name` in `Dioxus.toml`. Not investigated further.
- **The UI is shared, but not for free.** Dioxus mobile draws the same RSX in a WKWebView, so the `ui` crate and Tailwind classes work unchanged. Safe areas (`viewport-fit=cover`, `env(safe-area-inset-*)`), text size adjustment, focus zoom on small inputs, and tap target sizes still need iOS-specific CSS. Not reached because of the crash.
- **Networking, not reached either:** the simulator reaches the host's server on `127.0.0.1`; a physical device needs the host's LAN address; a deployed app needs HTTPS, which means choosing a TLS backend for `reqwest` on iOS (`native-tls` uses Security.framework). App Transport Security should not apply, because `reqwest` does not go through `URLSession`, but this was not verified.

## What happens

The setup was a client-only `mobile` crate next to `web`: it rendered the shared `ui` crate in Dioxus mobile (a WKWebView) and called the web server's `/api` with `reqwest`. It built and installed on the simulator with `dx serve --package mobile --platform ios`.

On launch the process stops immediately. dx only reports `Application [ios] exited gracefully`; the crash report (`~/Library/Logs/DiagnosticReports/mobile-<date>.ips`) shows:

- Exception: `EXC_BREAKPOINT` (`SIGTRAP`, "Trace/BPT trap: 5").
- Top frame: `___UIApplicationEvaluateRuntimeIssueForNoSceneLifecycleAdoption_block_invoke` in UIKitCore, reached from `-[UIApplication workspace:didCreateScene:withTransitionContext:completion:]`.
- The app's own frames end in tao's iOS event loop (`tao::platform_impl::platform::event_loop::EventLoop::run`), called from `dioxus_desktop::launch::launch_virtual_dom_blocking`, under `UIApplicationMain`.

In other words, UIKit deliberately traps because the app did not adopt the scene-based life cycle. It happens before any of this app's own code runs, so nothing in the app can work around it.

## Why

- Apple has announced that apps built with the SDK after iOS 26 must use the UIKit scene-based life cycle (`UIScene` / `UISceneDelegate`) or they will not launch (Apple's technote TN3187, "Migrating to the UIKit scene-based life cycle"). Xcode 27 ships that SDK, and the trap above is that rule.
- Dioxus mobile runs on `dioxus-desktop`, which uses tao for the window and the event loop. `dioxus-desktop` 0.7.10 depends on tao `^0.34`, whose iOS backend only has an application delegate and no scene support.
- tao added scene support in 0.37 (`src/platform_impl/ios/scene.rs`, a `TaoSceneDelegate`). It switches to it only when the app's `Info.plist` declares `UIApplicationSceneManifest`; the delegate class is then set in code when a scene connects. tao 0.38.0 is the latest release.
- Cargo cannot move Dioxus 0.7 onto tao 0.37: the `^0.34` requirement in `dioxus-desktop` excludes it, and the tao API changed between those releases.
- `dioxus-desktop` 0.8.0-alpha.4 depends on tao `^0.37.1` (and wry `^0.57`). dx (0.7.11 and 0.8.0-alpha.4) does not add `UIApplicationSceneManifest` to the generated `Info.plist` by itself, but `Dioxus.toml` accepts a custom one (`[application] ios_info_plist = "..."`).

## Options

None of these was tried beyond reading the sources.

| Option | What it takes | Assessment |
| --- | --- | --- |
| Dioxus 0.8 alpha | Pin `dioxus` and dx to the same `0.8.0-alpha.x`; ship a custom `Info.plist` with a `UIApplicationSceneManifest` (single scene) through `ios_info_plist` | Most likely to work today, but the whole workspace (web included) moves to a pre-release whose APIs can change between alphas, with thin documentation |
| Fork `dioxus-desktop` 0.7 | Patch it to tao 0.37+ (`[patch.crates-io]`) and adapt to the tao API changes | Large, ongoing maintenance for a sandbox |
| Build with an older SDK | Use Xcode 26 (iOS 26 SDK), where the missing scene life cycle is not yet fatal | Unverified: Xcode 26 may not run on macOS 27, and App Store submissions eventually require the current SDK |
| Wait | Re-check when Dioxus 0.8 is stable, and confirm that dx or the docs cover the scene manifest | No work now; the iOS app is blocked until then |
| Web on iOS | Use the web app in Safari (it is responsive); optionally make it installable as a PWA | Works today, but is not a native app |

This sandbox takes "wait" and keeps the web app.
