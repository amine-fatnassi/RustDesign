---
name: rust-design
description: Design and build native Rust desktop apps that look modern and stay tiny in memory (egui, winit, Windows). Includes a starter app that compiles, with a design kit, four themes, a sidebar layout, tables, settings and a screenshot script. Use this whenever someone wants a Rust GUI, desktop app, tray app, companion app, side window or in-game overlay; when an egui, eframe or iced app looks cheap, dated, cluttered or "like a debug tool"; when a Rust app should be lighter than Electron, Tauri or Overwolf; or when they ask for themes, a custom title bar, a design system or UI polish in Rust, even if they never say "design".
---

# Rust design

Build desktop apps that look considered and cost almost nothing to run. Two ideas carry everything here:

1. **Looks come from restraint and alignment, not decoration.** egui's defaults and the usual "cards everywhere" fix both read as cheap. Tables, hairlines, one accent and consistent sizes don't.
2. **You can't judge a layout from code.** Every flaw worth fixing in the app this came from was found by looking at a screenshot, never by reading. So the starter can photograph itself.

## Choose the path

| Situation | Do this |
|---|---|
| New app on Windows | Copy `assets/starter`, then follow the steps below |
| Existing egui or eframe app | Bring over `src/theme.rs` and the fonts, call `theme::install(&ctx)` once, then restyle screen by screen. Match its egui version: the starter targets 0.38, and egui renames things often |
| macOS or Linux | Keep `theme.rs` and `app.rs`; replace `window.rs` and `raster.rs` with eframe. `system_font` finds nothing there, so choose fallback fonts for that system |
| iced, Slint or another toolkit | The code doesn't carry over. Use `references/visual.md` and the screenshot habit |
| "It looks cheap" | Read `references/visual.md` first and name the exact flaws before changing anything |

## Steps

### 1. Learn what it's for
Find out what the person looks at most, what they do most, and what sits next to the app on screen (a game, an editor). If they point at an app they like, study its structure: what opens by itself, what needs a click, what stays on screen. Ask only what changes the design; decide the rest and say what you assumed.

### 2. Copy the starter and make it run
Copy `assets/starter` into the project, rename it in `Cargo.toml` and `main.rs`, and build it before changing anything. A working picture on the first day makes every later mistake visible.

| File | Holds |
|---|---|
| `src/theme.rs` | Every colour, size, font, icon and control. Screens never use a raw colour or invent a size |
| `src/app.rs` | The frame (bar, sidebar, sheet) and example screens. Keep the frame, replace the screens |
| `src/window.rs` | Frameless window, resizing, waking only when needed, `--shot` |
| `src/raster.rs` | Draws egui on the CPU, which is why it stays small. Leave it alone |

Use what `theme.rs` already has (`primary`, `button`, `tabs`, `segment`, `switch`, `heads`, `line`, `scroll`, `setting`, `chip`, `meter`, `card`) before writing a new control. Two versions of one control is the start of looking cheap.

### 3. Design the main screen first
Read `references/visual.md`. Then decide, in a sentence each: what is the one thing people look at first, what is the one main action, and what can be left out. Build it with real content of realistic length, since "Lorem" hides every overlap.

### 4. Look at it, then fix it
```
python <skill>/scripts/shots.py target/release/<app>.exe --screens home settings kit --themes ember day --sizes 900x560 1180x760 1800x1000
```
Open `shots/sheet.png` and actually look. Go through the list in `references/testing.md`. Do this for every screen, at the smallest, normal and maximised sizes, before saying a design is done. Expect to find something each time; on the starter itself this step found squeezed rows, square dots and touching columns.

### 5. Check what it costs
Measure private memory and idle processor use (`references/light.md` says how, and what to expect). An app that sits next to a game has to be near 0% when nothing changes.

### 6. Before anyone else gets it
Read `references/shipping.md`. Rust programs carry your Windows username inside them unless you prevent it, and screenshots carry people's names.

## Read when you need it

- `references/visual.md`: layout, type, colour, spacing, words, and the flaws that make an app look cheap with their fixes
- `references/egui.md`: egui behaviours that cost hours, with the working code
- `references/light.md`: how to stay small: CPU drawing, separate processes, pictures, fonts, background work
- `references/windows.md`: side windows, overlays over games, shortcuts, tray, single copy, not stealing the keyboard
- `references/testing.md`: what to look for in pictures, and how to test clicks without fooling yourself
- `references/shipping.md`: private details, release builds, notes

## Habits that matter most

- **Fix the kit, not the screen.** If a button looks wrong in one place, it's wrong in `theme.rs`.
- **Nothing appears by itself over someone's work.** Overlays and popups wait for a key or click unless the person asked otherwise. A permanent widget that seemed useful was the first thing the user of this design wanted gone.
- **Don't ask when the action is clear and can be undone.** A button that does its job and says so in a toast beats a dialog.
- **Say what you didn't test.** A stand-in for the real program proves less than the real program.
