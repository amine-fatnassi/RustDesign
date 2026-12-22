# Testing a design

## Look for these in every picture

- Text touching or overlapping its neighbour, above all at the smallest size
- Columns that don't line up with their heads; rows of uneven height
- A big empty hole at the largest size
- Things almost aligned: 2 px off looks worse than 20
- Two controls doing the same job in different styles
- More than one filled button in view
- Muted text that's hard to read, above all in the light theme
- Pictures stretched, blurred or with a border from their source
- The longest name, the empty list, the loading state and the error

Zoom into one part at twice the size: jagged circles and blurry text don't show in a small sheet. When something is wrong at the smallest size, fix the columns first; raise the minimum size only if the content truly needs it.

## Clicks

Pictures don't prove that buttons work. Drive the real window: move the pointer, press, and check the result outside the app (a file, a request, a window's size), not only that nothing crashed.

Make sure a pass means something:
- Check that the right window is in front before trusting "nothing appeared". A hidden overlay passes that test when the game simply isn't focused.
- Delete old pictures before taking new ones.
- Click many times and count misses. One success hides a control that ignores every tenth click.
- Take pictures with `--shot`, which shows no window, so the run doesn't steal focus from another test or from the person.

## Stand-ins

For an app that talks to another program, write a small stand-in that answers like the real one and prints every write it receives. Then check exact counts: one press, one write. It can't show that the real program agrees, so say which parts were only tested against it.

Before moving someone's mouse, pressing keys or taking focus on their computer, make sure they aren't in the middle of something.
