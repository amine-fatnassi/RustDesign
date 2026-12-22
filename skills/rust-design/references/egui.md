# egui, version 0.38

Behaviours that aren't obvious from the documentation. If the project uses another version, trust its compiler over this page.

**A scope moves the cursor.** Placing a button inside a row with `ui.scope_builder(max_rect(..))` leaves the cursor under that button, so the next row starts too early and rows get squeezed. For something placed by hand inside space you already allocated, use a child:
```rust
let mut cell = ui.new_child(UiBuilder::new().max_rect(at).id_salt(i));
button(&mut cell, "Stop");
```

**Small circles turn square** when textures are drawn without smoothing, because egui takes them from a texture. `theme::install` turns that off with `prerasterized_discs = false`.

**`item_spacing` applies between a table's head and its first row**, and between rows. Set `item_spacing.y = 0.0` before the head, not inside the loop.

**Draw rows with the painter.** Allocate one rectangle with `line`, then place text at `r.left() + column`. Nested horizontal layouts never line up between rows.

**Clip long names** with `ui.painter().with_clip_rect(cell)`. Text drawn by the painter doesn't wrap or stop by itself.

**`set_max_width` can make things wider** than their column. Use `ui.set_max_width(ui.available_width().min(680.0))`.

**Scroll bars belong at the window's edge**, not on the content. `theme::scroll` does it with a wider child, a clip rectangle, and the content held at the page's width.

**Ids:** `Id::new` is deprecated in 0.38. Use `Id::unique` for one fixed thing and `id_salt` for repeated things. Two scroll areas with the same id share a position.

**Changing theme while running:** colours are read through functions (`pal::ink()`), so set the theme and call `theme::apply(ctx)`. Colours kept in structs or constants would stay old.

**Repaint only when needed.** Background work calls `ctx.request_repaint()` when it finishes. Something that expires, like a toast, calls `request_repaint_after`. Calling `request_repaint()` on every frame keeps a processor core busy forever.

**Never block inside `ui`.** No network, disk scan or process call there. Send the work to a thread and draw what you have; show "Loading" where it's missing.

**Borrowing:** collect what was clicked in a local (`let mut toggled = None`), and change state after the loop.
