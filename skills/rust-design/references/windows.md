# Windows behaviour

## Frameless windows
`with_decorations(false)` and `with_undecorated_shadow(true)`. The app must then do itself: dragging, double-click to maximise, resizing at the edges (not while maximised) and the three buttons. `window.rs` and `app.rs` have all of it. Create the window hidden, draw once, then show it, or it flashes white.

## A window beside another program
- Find the other window by class and title, and skip hidden and minimised ones: some programs keep several of the same kind.
- Use the side with more room, inside the monitor's work area. Remember where the person moves it, and check that the spot is still on a screen next time.
- If it opens by itself, use `with_active(false)`. Taking the keyboard from someone mid-sentence or mid-game is the fastest way to be uninstalled.

## Overlays over a game
A layered window on top, drawn outside the game. Nothing is injected.

- Styles: `WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`, painted with `UpdateLayeredWindow` from premultiplied pixels (what `raster.rs` produces when cleared to 0).
- Works when the game is borderless or windowed. Say so in the app; exclusive fullscreen covers it.
- Show it only while the game is in front, and only after its shortcut is pressed.
- Check the game's rules on overlays and on what data may be shown. Read only from official local interfaces.

**Clickable parts.** `WS_EX_TRANSPARENT` sends every click to the game, so tabs can't be pressed. `HTTRANSPARENT` doesn't solve it, because it only passes clicks to windows of the same thread. Switch the style as the pointer moves instead:

```rust
// in the overlay's loop, every 15 ms while it's visible
let mut p = POINT::default();
unsafe { let _ = GetCursorPos(&mut p); }
let hot = tab_at(p.x - left, p.y - top, scale);
let through = if hot.is_some() { 0 } else { WS_EX_TRANSPARENT.0 };
unsafe { SetWindowLongPtrW(hwnd, GWL_EXSTYLE, base as isize | through as isize); }   // only when it changed

// in the window procedure: take the click, leave the keyboard with the game
WM_LBUTTONDOWN => CLICK.store(l.0 & 0xffff_ffff, Relaxed),
WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
```

- Keep the tabs in the same place on every page, or they move away from the pointer after each click: centre them, and use a fixed top.
- Fetch the game's data on another thread. When the loop waited for it, a click could go missing.

## Shortcuts
`GetAsyncKeyState` in the overlay's loop, only while the game is in front, works without taking the key from other programs. React to the press, not to the key being down, and require the exact modifiers. Let people change the key, and offer both "press" and "hold".

## One copy at a time
A named mutex: if it already exists, bring the open window forward and quit. Give test copies another name, window title and settings folder, or tests will find the person's real app and change its settings.

## Icon and start-up
`winresource` in `build.rs` puts the icon in the exe. Start with Windows through `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, off unless asked for, with an argument that starts it quietly.
