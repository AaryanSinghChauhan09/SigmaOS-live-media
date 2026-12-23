# SigmaOS-live-media

Animated live wallpaper / dynamic background manager for the SigmaOS
desktop. Declarative TOML configuration, atomic apply, and automatic
pause on battery saver.

- **Category:** Desktop
- **Kind:** component
- **Language:** Rust
- **License:** GPL-3.0-or-later

## What it does

- Manages animated wallpapers in four kinds: `video` (mpvpaper-style
  playback), `shader` (GLSL), `sequence` (image-sequence directory), and
  `image` (static fallback)
- Per-wallpaper playback options including `pause_on_battery`
- `apply` writes the resolved config atomically (temp file + rename) to
  the user config dir — a bad config never leaves a half-written file
- `validate`/`list`/`default` subcommands for scripting and debugging

## Configuration

Config lives at `$XDG_CONFIG_HOME/sigmaos/live-media.toml`
(`~/.config/sigmaos/live-media.toml` by default), e.g.:

```toml
wallpapers_dir = "/usr/share/sigmaos/wallpapers"
active = "neon"

[[wallpapers]]
name = "neon"
kind = "video"
path = "neon.mp4"          # relative to wallpapers_dir, or absolute

[wallpapers.playback]
loop_media = true
volume = 0
pause_on_battery = true
```

## Usage

```sh
cargo build --release

sigmaos-live-media validate [--file path]   # check a config file
sigmaos-live-media list     [--file path]   # list known wallpapers
sigmaos-live-media default                     # print default config as TOML
sigmaos-live-media apply    [--file path]   # atomically apply to config dir
```

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-theme](https://github.com/AaryanSinghChauhan09/SigmaOS-theme) — desktop theming
- [SigmaOS-wallpaper](https://github.com/AaryanSinghChauhan09/SigmaOS-wallpaper) — wallpaper assets/management
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — shipping desktop image
