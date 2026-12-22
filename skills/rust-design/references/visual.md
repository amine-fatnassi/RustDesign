# Visual design

The values are the starter's. They sit close to what Microsoft and Linear publish; the sources are at the end.

## Contents
1. What makes an app look cheap
2. Layout
3. Type
4. Colour
5. Spacing, corners and lines
6. Controls
7. Tables
8. Pictures and icons
9. Words

## 1. What makes an app look cheap

Name the flaws you can see before changing anything. These came from a real design that its user rejected as cheap, twice.

| Flaw | Why it reads as cheap | Fix |
|---|---|---|
| Everything in its own rounded grey box | Nothing is more important than anything else, and the boxes are louder than the content | One sheet; group with space and hairlines. A box only for something that stands alone |
| Big icon over a small label in the side menu | Phone pattern; wastes width and slows reading | 32 px rows: small icon, then the word |
| Heavy, round lettering everywhere | Shouts; bold stops meaning anything | Regular for text, Medium for names and buttons, SemiBold for titles only |
| Purple-tinted greys with several candy colours | Looks like a template | Neutral greys, one accent, two colours that carry meaning |
| Corners of 12 to 18 px and 40 px controls | Toy-like, and little fits | 6 px on controls, 8 px on cards, 28 to 32 px tall |
| Numbers that don't line up | Reads as careless | A font with equal-width digits; right-align amounts |
| Stretched when maximised | A hole in the middle of every table | Stop the page at about 1200 px and centre it |
| Pictures with their source's black border | Looks pasted in | Crop the border; same corner on every picture |

## 2. Layout

- An inverted L: the title bar and sidebar share the darkest grey, and the page is a lighter sheet with a 10 px corner. That one step does the work of several borders.
- The sidebar is quieter than the page. Muted words, one raised row for where you are, accent on that row's icon only. Settings and the account sit at the bottom.
- The title bar earns its place: logo and name, search (Ctrl K), one important action, window buttons. Drag by the empty part, double-click to maximise.
- One main action per view, in the filled colour. Everything else is grey.
- Put settings in the settings screen, not on the page they affect.

## 3. Type

| Use | Size | Weight |
|---|---|---|
| Page title | 25 | SemiBold |
| Section | 17 | SemiBold |
| Card title | 14 | SemiBold |
| Names, buttons, tabs | 13 | Medium |
| Text | 13 | Regular |
| Hints, column heads | 12 | Regular, muted |

Nothing below 12. Sentence case, no all-caps labels. The starter ships Geist, whose digits have equal width and whose licence (OFL) allows bundling; keep the licence file next to it. Choose another family if the subject calls for one, and check that names in other scripts fall back to a system font.

## 4. Colour

Colours are roles, so a theme is one line in `theme.rs`:

| Role | For |
|---|---|
| `deep` | Title bar and sidebar |
| `bg` | The page |
| `surface` | Cards, hover on rows |
| `raised` | Buttons, tracks, the chosen row |
| `line`, `hair()` | Edges; hairlines between things |
| `ink`, `muted` | Words; supporting words |
| `accent` | What is chosen or can be acted on now. Text and thin marks |
| `fill` | Behind white words: the main button, switches. Darker than `accent` so white stays readable |
| `good`, `bad` | Meaning only: better or worse, done or failed |

- In dark themes, higher means lighter. In light themes the page is white and the frame is grey.
- `good` is blue, not green, so it still differs from `bad` for people who can't tell red from green. Never let colour be the only sign: write "Stopped" too.
- Large areas of accent look cheap. If you squint and see more than one or two accent spots, remove some.
- Check a light theme early, even if dark is the default. It shows weak contrast at once.

## 5. Spacing, corners and lines

- 8 between controls, 16 inside cards, 24 from the page's edge. Vary spacing to show what belongs together: tight inside a group, wide between groups.
- 6 px corners on controls, 8 px on cards, 10 px on the sheet. A corner inside another is the smaller one.
- Lines are 1 px and faint (`hair()` is ink at 8.5%). If you notice a line before its content, it's too strong.
- Shadows only under things that float: menus, popups, toasts.

## 6. Controls

- `tabs`: views of one thing, underlined. `segment`: a small either/or. Don't stack two rows of underlined tabs; make the inner one a `segment`.
- `tab`: choices of varying length that wrap.
- `switch` takes effect at once. No Save button next to it.
- Every icon-only button has a tooltip and an accessible name (`widget_info`). Every control shows keyboard focus (`focus_ring`).
- Motion answers an action, in about 0.14 s. Nothing moves by itself.

## 7. Tables

Anything with more than three rows of the same shape is a table, not a stack of cards.

- One list of column positions, used by `heads` and by every row.
- Two lines per row at most: the name in Medium, the detail muted below. 44 to 52 px tall.
- Amounts right-aligned under right-aligned heads.
- Small bars or charts inside the row beat a separate chart. Colour only the values that mean something.

## 8. Pictures and icons

- One icon set, one weight: 16 in the sidebar, 14 to 15 in buttons.
- To add icons, cut the Lucide font down to the ones in use:
  `pyftsubset lucide.ttf --unicodes=e0f5,e151 --output-file=icons.ttf` (from `pip install fonttools`). Take the codes from the same Lucide version as the font, since they change between versions, and keep the ones already in `theme.rs`.
- Give pictures one corner radius relative to their size and a 1 px inner edge at about 7% white, so dark art doesn't bleed into a dark page.
- Artwork behind a header fades into the page on the text's side and at the bottom.

## 9. Words

- Name things as the person would: "Start with Windows", not "Autostart daemon".
- Buttons say what happens, and the toast repeats the verb: "Push runes", then "Pushed runes for Katarina".
- An error says what happened and what to do next. An empty screen says how to fill it.
- Hints only where the name isn't enough.

## Sources

- Linear: <https://linear.app/now/how-we-redesigned-the-linear-ui>, <https://linear.app/now/behind-the-latest-design-refresh>
- Microsoft: <https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/layering>, <https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/geometry>, <https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography>, <https://learn.microsoft.com/en-us/windows/apps/design/basics/content-basics>
