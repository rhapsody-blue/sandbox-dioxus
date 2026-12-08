# CLAUDE.md

@AGENTS.md

## Claude Code specific notes

- The iOS build needs Xcode on the macOS host, unlike the rest of the repository, which runs in Docker (see the root CLAUDE.md). Ask the user before installing Rust, iOS targets, dx, or Homebrew packages on the host.
- To see the app, use the iOS Simulator tools: attach to the simulator, then launch the app that `dx serve --package mobile --platform ios` built. Do not pass `--device` for the simulator (see Pitfalls in AGENTS.md).
