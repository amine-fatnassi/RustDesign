# Staying light

Measured on one Windows 10 PC, private memory, release builds:

| | Memory | Idle processor |
|---|---|---|
| The starter, window open | 7 MB | 0% |
| A full app's narrow window with pictures and network data | 17 to 18 MB | 0 to 0.3% |
| The same app's tray process | 3 MB | about 0% |

Treat these as a rough target, and measure your own.

## Where memory goes

- **The graphics driver.** Opening a GPU context costs a small app more than everything else in it. `raster.rs` draws egui's triangles on the CPU instead and hands the picture to Windows. That suits an app that redraws when something changes. For video, 3D, or constant full-window animation, use the GPU and accept the cost.
- **Pictures.** Decode in the background, shrink to the exact size shown (`size * pixels_per_point`), keep only the small one, and keep a limit on how many. A 1200 px picture shown at 40 px costs about 900 times what it needs to.
- **Fonts.** Ship two or three weights. Map the system's big fallback fonts with `memmap2` instead of reading them, so only the glyphs in use are loaded.

## Where processor time goes

- `ControlFlow::Wait`, and a wake time only when something asks for one.
- At most about 80 frames a second, however fast the mouse reports.
- When the window is uncovered, show the last picture again instead of drawing a new one.
- Ask slow programs for data once a second, on another thread.

## Separate processes

If the app lives in the tray, let the tray be its own process and start the same exe with an argument for each window. Closing a window then frees everything it used, a crash in a window doesn't take the tray down, and the part that runs all day stays at a few megabytes. Share settings through a file, and have open windows notice when it changes.

## Caching network data

Keep answers on disk with a time limit that fits the data: patch data for days, a live match not at all. Show the stored copy at once and refresh behind it.

## Measuring

```powershell
$p = Get-Process myapp
(Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -Filter "IDProcess=$($p.Id)").WorkingSetPrivate / 1MB
$a = $p.TotalProcessorTime.TotalSeconds; Start-Sleep 5; $p.Refresh(); ($p.TotalProcessorTime.TotalSeconds - $a) * 20   # % of one core
```
Use a release build, wait until pictures have loaded, and keep the mouse off the window for the idle figure.
