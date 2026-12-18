# Shelfie

[![CI](https://github.com/tiagoodevs/shelfie/actions/workflows/ci.yml/badge.svg)](https://github.com/tiagodevs/shelfie/actions/workflows/ci.yml)
![Status](https://img.shields.io/badge/status-early%20development-orange)
![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white)
![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)
![TypeScript](https://img.shields.io/badge/TypeScript-6-3178C6?logo=typescript&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-2024_edition-000000?logo=rust)
![Bun](https://img.shields.io/badge/Bun-1.x-000000?logo=bun)
![Platform](https://img.shields.io/badge/platform-Linux-lightgrey?logo=linux&logoColor=black)
![License](https://img.shields.io/badge/license-MIT-blue)

A compact, utilitarian screenshot manager. Take captures, browse them in a grid or list, and manage files from a preview panel. The look is deliberately plain: dense, flat, dark by default, and in the spirit of ShareX.

> **Status:** early development. The app builds and passes its checks, but capture has not yet been verified end to end on a real desktop. See [Known limitations](#known-limitations).

## Features

- **Captures page**
  - Grid view with lazily loaded thumbnails, or a list view with name, date, dimensions and size.
  - Search by file name, and sort by date, name or size.
  - Preview panel with the full image and metadata.
  - Actions: copy to clipboard, open, show in folder, rename, and delete with confirmation.
  - Keyboard navigation: arrow keys, Enter to open, Delete to remove, Esc to close.
- **Capture**
  - _Capture screen_ takes a full-screen screenshot.
  - _Capture area_ opens the desktop's screenshot picker.
  - Both go through the `xdg-desktop-portal` Screenshot API, so they work on Wayland.
- **Settings**
  - General: save folder, filename pattern, image format (PNG, JPG, WebP) and quality.
  - Hotkeys: capture region, fullscreen and active window, with press-to-record input and conflict detection.
  - After capture: copy to clipboard and open preview.
  - Behavior: start with the system.
  - Changes save automatically after a short debounce, and invalid values show inline errors.

## How it compares

Shelfie is narrower than most screenshot tools. It focuses on taking a capture and then managing the local library.

| Tool                                         | Platforms                                    | License / price   | Strengths                                                                                                                                                 | Where Shelfie differs                                                     |
| -------------------------------------------- | -------------------------------------------- | ----------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| **Shelfie**                                  | Linux (GNOME/Wayland via the desktop portal) | MIT, free         | Browsable library with grid and list views, search, sort, preview, and file actions in one window. Built on Tauri, so it doesn't bundle a browser engine. | No annotation, screen recording, OCR, or uploads yet. Linux only for now. |
| [ShareX](https://github.com/ShareX/ShareX)   | Windows                                      | GPL-3.0, free     | Capture and recording, many upload destinations, history, and a deep set of automation and productivity tools.                                            | Windows only. Much larger feature set and settings surface.               |
| [Flameshot](https://flameshot.org)           | Linux, Windows, macOS                        | GPL-3.0, free     | Fast capture with in-place annotation and a command-line interface.                                                                                       | No library browser. Annotation and editing are Shelfie's gap.             |
| [Greenshot](https://getgreenshot.org)        | Windows                                      | Free, open source | Simple capture and annotation, with export to Office, printers, and image hosts.                                                                          | Windows only. No library browser.                                         |
| [Spectacle](https://apps.kde.org/spectacle/) | Linux (KDE Plasma)                           | Open source, free | Capture and annotation, built into the KDE desktop.                                                                                                       | Tied to KDE. No library browser.                                          |
| Snagit                                       | Windows, macOS                               | Paid              | Capture, annotation, video, scrolling capture, and a full workflow with sharing.                                                                          | Paid, and much heavier.                                                   |

Choose Shelfie if you want a small, free app on Linux to take screenshots and keep a browsable local library. Choose another tool if you need annotation, recording, or uploads today.

## Requirements

- [Bun](https://bun.sh) 1.x
- [Rust](https://rustup.rs) 1.85 or newer (the project uses the 2024 edition)
- Tauri's Linux system dependencies. On Debian or Ubuntu:

  ```sh
  sudo apt-get install build-essential curl wget file libwebkit2gtk-4.1-dev \
    libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
  ```

  For other distributions, see the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

- For capture: a running `xdg-desktop-portal` with a backend for your desktop (for example `xdg-desktop-portal-gnome` on GNOME).

## Getting started

```sh
bun install
bun run tauri dev      # run the desktop app with hot reload
```

To build a release bundle:

```sh
bun run tauri build
```

## Nix

The repository includes a flake that builds the app with Nix on `x86_64-linux` and `aarch64-linux`. You need Nix with flakes enabled. Put this in `~/.config/nix/nix.conf` if it isn't already:

```
experimental-features = nix-command flakes
```

Run the app without installing it:

```sh
nix run github:tiagoodevs/shelfie
```

Build it locally, which puts the output in `./result`:

```sh
nix build
./result/bin/shelfie
```

If you're working from a clone, use `nix run .` or `nix build .` instead. Nix only includes files that git tracks, so new files need to be added with `git add` first.

The flake's build recipe is in [`nix/package.nix`](nix/package.nix). When you change JavaScript dependencies, the fixed `outputHash` for the `bun install` step must be updated. Run `nix build` and copy the hash Nix reports into that file.

## NixOS

NixOS operates differently to Nix as it uses file based configurations. To install Shelfie, you also need nix flakes set up. If you do not know how to, you can follow this guide [here](https://nixos.wiki/wiki/Flakes)

Add the following input into your `/etc/nixos/flake.nix` file:

```nix
inputs = {
  shelfie.url = "github:tiagoodevs/shelfie";
};
```

Add the following into your environment.systemPackages

```nix
environment.systemPackages = [
  inputs.shelfie.packages.${pkgs.system}.default
];
```

Rebuild with:

```sh
sudo nixos-rebuild switch
```

Or if you use nh:

```sh
nh os switch
```

## Scripts

| Command                      | What it does                                                             |
| ---------------------------- | ------------------------------------------------------------------------ |
| `bun run dev`                | Starts only the Vite dev server. Backend calls fail outside Tauri.       |
| `bun run tauri dev`          | Runs the full desktop app in development mode.                           |
| `bun run tauri build`        | Produces a release build and platform bundles.                           |
| `bun run build`              | Typechecks and builds the frontend into `dist/`.                         |
| `bun run typecheck`          | Runs `tsc --noEmit`.                                                     |
| `bun run lint`               | Runs the typecheck, then `cargo clippy` with warnings treated as errors. |
| `cd src-tauri && cargo test` | Runs the Rust unit tests.                                                |
| `cd src-tauri && cargo fmt`  | Formats the Rust code. CI checks this with `--check`.                    |

## Continuous integration

[`.github/workflows/ci.yml`](.github/workflows/ci.yml) runs on every push to `main` and on every pull request. It runs on `ubuntu-24.04` and:

1. Installs the Tauri system dependencies.
2. Installs JavaScript dependencies with `bun install --frozen-lockfile`.
3. Builds the frontend (`bun run build`).
4. Lints the frontend and Rust code (`bun run lint`).
5. Checks Rust formatting (`cargo fmt --check`).
6. Runs the Rust tests (`cargo test`).

macOS and Windows are not in CI yet.

## Project structure

```
src/                      React frontend
  api/                    typed wrappers around Tauri commands (only file that calls invoke)
  components/             shared UI and layout
  features/captures/      captures list, preview, keyboard navigation
  features/settings/      settings sections, validation, autosave
  pages/                  CapturesPage, SettingsPage
  styles/                 CSS variables (tokens) and component styles
src-tauri/                Rust backend (Tauri 2)
  src/capture.rs          screenshot requests through the portal, encoding, naming
  src/captures.rs         listing, search, sort, rename, delete, reveal, copy
  src/thumbnails.rs       thumbnail generation and cache
  src/settings.rs         settings model, validation, persistence
  src/platform.rs         autostart, asset protocol scope, folder picker
  src/commands.rs         Tauri command handlers
flake.nix                  Nix flake (packages and apps)
nix/package.nix             Nix build recipe for the app
.github/workflows/        CI
```

## Where files live

| What               | Location on Linux                               |
| ------------------ | ----------------------------------------------- |
| Captures (default) | `~/Pictures/shelfie`                            |
| Settings           | `~/.config/com.tiagodevs.shelfie/settings.json` |
| Thumbnail cache    | `~/.cache/com.tiagodevs.shelfie/thumbs`         |

The save folder can be changed in Settings. Renaming and deleting only affect files inside that folder.

## Known limitations

- **Hotkeys are not active.** The settings exist, but global hotkey registration is not implemented. Use the capture buttons instead.
- **Capture depends on the desktop portal.** The "capture area" mode uses the desktop's own picker. The portal has no window-only mode, so picking a window depends on that picker.
- **WebP output is lossless.** The bundled encoder does not support lossy WebP, so the quality setting only applies to JPG.
- **Filename dates are UTC.**
- **Delete is permanent.** Files are not moved to the trash.
- **Not yet implemented:** upload, the system tray, and notifications.

## Contributing

1. Install the prerequisites above and run `bun install`.
2. Make your change. Keep components small and follow the existing patterns in the folder you're changing.
3. Before opening a pull request, run:

   ```sh
   bun run lint
   bun run build
   cd src-tauri && cargo fmt -- --check && cargo test
   ```

## License

Shelfie is released under the [MIT License](LICENSE).
