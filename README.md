# RustDesign

A skill that teaches Claude, and other coding agents that read `SKILL.md` files, to build native Rust desktop apps that look modern and stay very light.

![The starter app](pictures/services.png)

It comes with a starter app that compiles. On the PC it was made on, with its window open, it used about **7 MB of memory and 0% processor time when idle**, as one 6 MB exe.

| Daylight theme | Design kit |
|---|---|
| ![Daylight theme](pictures/daylight.png) | ![Design kit](pictures/kit.png) |

## Install

Copy the skill into Claude Code's skills folder.

Windows (PowerShell):
```powershell
git clone https://github.com/amine-fatnassi/RustDesign.git
New-Item -ItemType Directory -Force "$HOME\.claude\skills" | Out-Null
Copy-Item -Recurse RustDesign\skills\rust-design "$HOME\.claude\skills\"
```

macOS or Linux:
```bash
git clone https://github.com/amine-fatnassi/RustDesign.git
mkdir -p ~/.claude/skills && cp -r RustDesign/skills/rust-design ~/.claude/skills/
```

Start a new session, then ask for what you want: "build me a small Rust tray app for my backups", or "my egui app looks cheap, fix it". You can also call it by name with `/rust-design`.

## What's inside

| | |
|---|---|
| [`SKILL.md`](skills/rust-design/SKILL.md) | The steps, from first idea to release |
| [`assets/starter`](skills/rust-design/assets/starter) | The starter: design kit, four themes, sidebar, table, settings, frameless window |
| [`scripts/shots.py`](skills/rust-design/scripts/shots.py) | Photographs every screen in every size and theme |
| [`references/visual.md`](skills/rust-design/references/visual.md) | What makes an app look cheap, and what to do instead |
| [`references/egui.md`](skills/rust-design/references/egui.md) | egui behaviours that cost hours |
| [`references/light.md`](skills/rust-design/references/light.md) | Staying small in memory and processor time |
| [`references/windows.md`](skills/rust-design/references/windows.md) | Side windows, game overlays, shortcuts, tray |
| [`references/testing.md`](skills/rust-design/references/testing.md) | What to look for, and tests that mean something |
| [`references/shipping.md`](skills/rust-design/references/shipping.md) | Keeping private details out of what you publish |

## Try the starter by itself

It needs Windows and [Rust](https://rustup.rs).
```
cd skills/rust-design/assets/starter
cargo run --release
```

The starter's window code is for Windows. The design guide works anywhere, and the kit works with any egui 0.38 app.

## Where it comes from

Everything here was learned building [RustBush](https://github.com/amine-fatnassi/RustBush), a light League of Legends companion, including the versions that looked cheap.

Fonts: Geist (OFL) and Lucide icons (ISC). Their licences are in [`assets/starter/assets/fonts`](skills/rust-design/assets/starter/assets/fonts).
