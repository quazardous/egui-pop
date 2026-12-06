# The gallery

The gallery (`crates/egui-pop-gallery`, not published) is the catalogue
of egui-pop, itself a plugin application: each page is a story a plugin
registers.

```sh
cargo run -p egui-pop-gallery -- --theme pop-light --page zones
cargo run -p egui-pop-gallery -- --help
```

**The media pages.** The viewer's MP4 page (feature `video`, GStreamer) and
YouTube page (feature `webview`, WebKitGTK, Linux only) need the system's
libraries to build, so they are off by default. `cargo gallery` (short for
`cargo xtask gallery`) asks pkg-config for them, turns on each feature it can
build, prints a line per feature, off with the packages to install, then runs
the gallery:

```sh
cargo gallery                          # what the system allows
cargo gallery --check                  # only print the decision
cargo gallery --release -- --page viewer
cargo gallery --no-detect --features video   # only what is asked
```

`video` needs `gstreamer-1.0`, `gstreamer-base-1.0`, `gstreamer-app-1.0` and
`gstreamer-video-1.0` (Fedora: `gstreamer1-devel gstreamer1-plugins-base-devel`;
Debian/Ubuntu: `libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev`); its demo
clip is written with the AVI muxer of the good plugins (`gstreamer1-plugins-good`,
`gstreamer1.0-plugins-good`). `webview` needs `webkit2gtk-4.1` and `gtk+-3.0`
(Fedora: `webkit2gtk4.1-devel`; Debian/Ubuntu: `libwebkit2gtk-4.1-dev`). Off
Linux, `webview` stays off and `video` is probed the same way, through the
pkg-config files of GStreamer's installers.

**Driven by an agent.** `cargo gallery --features inspection` opens the
`egui_inspection` endpoint Rerun's `egui-mcp` attaches to, on loopback and
without authentication: the accessibility tree, clicks by label,
screenshots and waits ([Driving the gallery with egui-mcp](inspection.md)).
It bypasses the bridge's mode, the agent socket's grants and its input
lock, so an agent behind it acts as the user and can click a
confirmation or a pairing dialog: development builds only, never an
application you ship.

Options: `--theme`, `--density` (`comfortable` or `compact`),
`--accent`, `--reduced-motion`, `--page` (the page shown first),
`--lang` (the language setting's default: `en`, `fr` or `system`),
`--quit-after <frames>`, `--dump-debug`, `--no-persistence` and
`--detach <panel>` (a panel opened in a window of its own at start) for
scripted runs, and
`--platform` (the desktop's own platform services: a single instance
answering `gallery://page/<name>` links, notifications, a tray icon, the
global shortcut Ctrl+Alt+G, logs and crash reports in the user's state
directory; without it they are simulated and nothing reaches the
desktop).

The side bar lists the pages in egui-pop's own tree view
([the tree](tree.md)), one scroll for all, their groups as folders. A click
or Enter opens a page; the arrows walk the list, Left and Right fold and open
a group, letters find a row. The folds are kept with the window's layout, and
the group of the page shown opens by itself.

A field above the list filters it ([the tree's filter](tree.md#filter)): a page
shows when every word typed is in its title, its description or its group,
ignoring case and accents, its group opened for it; the words found are
underlined in the titles, and "3 of 63" beside the field says how many rows
match. Ctrl+F or `/` in the list goes to the field, Down goes back to the list
on the first match, Escape clears the field and then leaves it. The folds kept
are left as they were.

A page scrolls, each keeping its place, as its playground does: a shell panel
gives no scroll area of its own ([bare panels](workbench.md#panels-in-areas)). Those
that stay inside the zone by themselves are marked (`shell::FILLS_THE_ZONE`): the
pages with a scroll area of their own around nearly all of them (`overview`,
`tokens`, `builtins`, `icons`, `grading`, `inputs`, `platform`, `sliders`), and
`graph-file`, a canvas and the file beside it sized to what is left. A canvas in
a scrolling page keeps the wheel over itself. A test walks every page in a short
window.

**What survives a restart** (eframe's `persistence`): the folds of the page list,
the stacked sections, the panels' sizes and how far pages are scrolled (egui's
memory), the workbench's layout, and on the desktop the window's size and place.
They are in a file in the application's data directory, or in the browser's local
storage for this origin on the web, where egui's memory is under its shared key
`egui_memory_ron` and they are written when the page loses the focus and
every 30 seconds. The page, the theme and the settings start over. `--size` wins
over the size kept. `--no-persistence` or `--quit-after` run the gallery with
nothing read and nothing kept, as `tools/wbox/app.sh` does.

Pages: `overview` (the theme overview), `tokens`, `builtins` (egui's
built-ins, and egui-pop's kit-drawn checkbox, radio, rows and chips), `roles` (layout by role: text roles, spacing by intent, cards and buttons by tone, rows and grids on one baseline), `regions` (slot regions: cards around and over an image, folding by priority), `scoped` (egui's own buttons, toggles, combo box and text fields restyled by the kit in a scope), `theme-editor` (the theme editor), `fonts` (candidate font pairs side by side), `icons`, `indicators` (dots, badges, pips, flags, swatches), `notes` (inline messages in every severity: wrapped, selectable, copyable, with folded details), `sections` (collapsible sections stacked in a panel), `folds` (groups folding inside a panel, a hand-built tree's rows with their toggles), `motion` (the motion clock), `values`, `history` (the application's history: its panel's list, a click jumping to a step), `sliders`, `faders` (vertical sliders as a strip of faders, knobs in their three layouts, sliders in narrow slots, a standalone section band), `compact` (controls for a slot of a given size: scrub fields, compact cells, a value's marks, value bars, menu rows), `ramps` (sliders and knobs drawn in a colour ramp from their minimum's colour to their maximum's: the colour at the value, or the whole ramp on the track), `inputs` (decorated inputs, field states and Tab order),
`menus`, `toolbars` (toolbars of commands, More tools, a tool palette), `dialogs`, `files` (the file chooser), `toasts`, `tips` (tips of the day and
hints), `about` (Help > About: what the gallery says about itself, its
version info to copy), `progress`,
`placeholders` (skeletons and empty states), `viewport` (the image
viewport), `viewport-labels` (labels over a bright and a dark image), `navigator` (the zoom control and the navigator), `images`,
`grading` (curves and colour wheels), `cursors` (tool cursors, brush
outlines and the loupe), `node-graph` (the node graph editor), `graph-file` (the node graph editor over a YAML file), `display` (wide gamut and HDR surfaces),
`preview` (a custom dialog previewing an export in a viewport), `tree`
(the live tree), `list-items` (dense rows on their own and in a tree,
property rows in a selection panel), `table` (lists and tables), `plot` (charts: a time
series with a time cursor, a scatter and bars), `plot-time` (a plot over a
timeline's time), `text-log` (a text log on the data table: level chips, a
filter, the tail followed, the rows at the playhead), `library` (the photo
library), `timeline` (timelines over seconds, a timecode and bars and beats), `tracks` (tracks of clips), `dj` (two DJ decks: hot cues, loops, sync, the waveform dragged under a fixed playhead), `editor` (a video editor: split, ripple delete, in and out marks, a transport row), `text-editor`,
`code-editor`, `terminal`, `zones` (zones and blocks), `workbench`,
`palettes`, `arrangements`, `contexts` (the context stack: places and modes, and the status bar that follows them), `clipboard` (typed items copied between palettes, paste special's previews), `links` (one policy for every link: declared links, links that ask first, local files, an agent's request), `viewer` (help pages, markdown, a safe subset of HTML and images in a panel), `strips` (the activity bar, and status items: live states, a popover, hover cards), `jobs` (a pretend host's
background jobs), `frame`, `scale`, `pointer` (pointer gesture profiles),
`platform` (the platform services),
`settings`, `i18n` (translations), `debug` (the debug
bridge), `linked-panels` (a list driving a slow preview in another
panel, closed, moved or detached) and `selection` (a tree, a list and a
canvas sharing one selection and one hovered item). `Alt+Down` and `Alt+Up` go to the next and previous page,
`Ctrl+Shift+T` to the next theme.

It also builds for the web (`wasm32-unknown-unknown`, with Trunk from
`crates/egui-pop-gallery`), and runs offscreen in a nested compositor
for scripted runs and screenshots ([tools/wbox](../tools/wbox)). Its
pages are also the snapshot tests (see [Testing](testing.md)).

**Examples.** The crate also holds whole applications built on egui-pop:
`threading` (frame times under load, [Threading](threading.md)) and
`rerun_like`, a viewer with the Rerun viewer's look and layout
(`cargo run -p egui-pop-gallery --example rerun_like`,
[A Rerun-like viewer](rerun-like.md)).

## Screenshots

Every snapshot the gallery's tests keep, by kind, four to a row. They
are regenerated with the tests (see [Testing](testing.md)), so they show
the current state. Click one for its full size.

A picture is cut to what it tests: a page's shows the page and its
playground, without the gallery's bars; one that drives the side bar,
the bottom area or the status bar shows everything under the top bar;
what floats over the window (a dialog, a menu, a toast) is shown whole.
The bars have [their own pictures](#the-bars).

### Look and feel

Themes, design tokens, the theme editor, icons and scaling.

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/overview-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/overview-pop-dark.png" width="200" alt="overview-pop-dark"></a><br>overview-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/overview-pop-dark@2x.png"><img src="../crates/egui-pop-gallery/tests/snapshots/overview-pop-dark@2x.png" width="200" alt="overview-pop-dark@2x"></a><br>overview-pop-dark@2x</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/overview-pop-high-contrast.png"><img src="../crates/egui-pop-gallery/tests/snapshots/overview-pop-high-contrast.png" width="200" alt="overview-pop-high-contrast"></a><br>overview-pop-high-contrast</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/overview-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/overview-pop-light.png" width="200" alt="overview-pop-light"></a><br>overview-pop-light</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/tokens-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/tokens-pop-dark.png" width="200" alt="tokens-pop-dark"></a><br>tokens-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/icons-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/icons-pop-dark.png" width="200" alt="icons-pop-dark"></a><br>icons-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/icons-pop-high-contrast.png"><img src="../crates/egui-pop-gallery/tests/snapshots/icons-pop-high-contrast.png" width="200" alt="icons-pop-high-contrast"></a><br>icons-pop-high-contrast</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/icons-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/icons-pop-light.png" width="200" alt="icons-pop-light"></a><br>icons-pop-light</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/icons-pop-light-compact.png"><img src="../crates/egui-pop-gallery/tests/snapshots/icons-pop-light-compact.png" width="200" alt="icons-pop-light-compact"></a><br>icons-pop-light-compact</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/scale-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/scale-pop-dark.png" width="200" alt="scale-pop-dark"></a><br>scale-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/theme-editor-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/theme-editor-pop-dark.png" width="200" alt="theme-editor-pop-dark"></a><br>theme-editor-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/theme-editor-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/theme-editor-pop-light.png" width="200" alt="theme-editor-pop-light"></a><br>theme-editor-pop-light</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/theme-editor-fonts-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/theme-editor-fonts-pop-dark.png" width="200" alt="theme-editor-fonts-pop-dark"></a><br>theme-editor-fonts-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/fonts-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/fonts-pop-dark.png" width="200" alt="fonts-pop-dark"></a><br>fonts-pop-dark</td>
  </tr>
</table>

<details><summary>The overview in the other built-in themes</summary>

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/overview-catppuccin-latte.png"><img src="../crates/egui-pop-gallery/tests/snapshots/overview-catppuccin-latte.png" width="200" alt="overview-catppuccin-latte"></a><br>overview-catppuccin-latte</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/overview-catppuccin-mocha.png"><img src="../crates/egui-pop-gallery/tests/snapshots/overview-catppuccin-mocha.png" width="200" alt="overview-catppuccin-mocha"></a><br>overview-catppuccin-mocha</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/overview-github-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/overview-github-dark.png" width="200" alt="overview-github-dark"></a><br>overview-github-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/overview-github-dark-high-contrast.png"><img src="../crates/egui-pop-gallery/tests/snapshots/overview-github-dark-high-contrast.png" width="200" alt="overview-github-dark-high-contrast"></a><br>overview-github-dark-high-contrast</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/overview-github-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/overview-github-light.png" width="200" alt="overview-github-light"></a><br>overview-github-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/overview-github-light-high-contrast.png"><img src="../crates/egui-pop-gallery/tests/snapshots/overview-github-light-high-contrast.png" width="200" alt="overview-github-light-high-contrast"></a><br>overview-github-light-high-contrast</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/overview-gruvbox-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/overview-gruvbox-dark.png" width="200" alt="overview-gruvbox-dark"></a><br>overview-gruvbox-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/overview-gruvbox-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/overview-gruvbox-light.png" width="200" alt="overview-gruvbox-light"></a><br>overview-gruvbox-light</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/overview-one-dark-pro.png"><img src="../crates/egui-pop-gallery/tests/snapshots/overview-one-dark-pro.png" width="200" alt="overview-one-dark-pro"></a><br>overview-one-dark-pro</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/overview-one-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/overview-one-light.png" width="200" alt="overview-one-light"></a><br>overview-one-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/overview-solarized-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/overview-solarized-dark.png" width="200" alt="overview-solarized-dark"></a><br>overview-solarized-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/overview-solarized-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/overview-solarized-light.png" width="200" alt="overview-solarized-light"></a><br>overview-solarized-light</td>
  </tr>
</table>

</details>

### Widgets

Egui's built-ins in egui-pop's style, and restyled by a kit in a scope, values, the history (its list, an agent's step, one undone), sliders, faders and knobs, compact controls (scrub fields, cells, value marks and bars, menu rows), colour ramps (a white balance, a saturation, an exposure and a clipping warning, in the colour at the value or on the whole track; the theme's own fill in high contrast), inputs keeping to a narrow panel (a slider's value, a number's field), inputs (decorators, field states, Tab order), menus, toolbars (icons, titles, More tools, a tool palette), dialogs (movable ones, a clear backdrop), file choosing (and an image's preview), toasts, micro-indicators (still under reduced motion), notes (every severity with long text), collapsible sections (folded, resized, a windowed one scrolled to its end, pulled with empty room under the last), folds inside a panel and a hand-built tree's rows, and progress (bars, rings, meters, spinners; still under reduced motion).

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/indicators-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/indicators-pop-dark.png" width="200" alt="indicators-pop-dark"></a><br>indicators-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/indicators-pop-high-contrast.png"><img src="../crates/egui-pop-gallery/tests/snapshots/indicators-pop-high-contrast.png" width="200" alt="indicators-pop-high-contrast"></a><br>indicators-pop-high-contrast</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/indicators-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/indicators-pop-light.png" width="200" alt="indicators-pop-light"></a><br>indicators-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/indicators-reduced-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/indicators-reduced-pop-dark.png" width="200" alt="indicators-reduced-pop-dark"></a><br>indicators-reduced-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/sections-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/sections-pop-dark.png" width="200" alt="sections-pop-dark"></a><br>sections-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/sections-pop-high-contrast.png"><img src="../crates/egui-pop-gallery/tests/snapshots/sections-pop-high-contrast.png" width="200" alt="sections-pop-high-contrast"></a><br>sections-pop-high-contrast</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/sections-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/sections-pop-light.png" width="200" alt="sections-pop-light"></a><br>sections-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/sections-resized-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/sections-resized-pop-dark.png" width="200" alt="sections-resized-pop-dark"></a><br>sections-resized-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/sections-pulled-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/sections-pulled-pop-dark.png" width="200" alt="sections-pulled-pop-dark"></a><br>sections-pulled-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/sections-scrolled-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/sections-scrolled-pop-dark.png" width="200" alt="sections-scrolled-pop-dark"></a><br>sections-scrolled-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/folds-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/folds-pop-dark.png" width="200" alt="folds-pop-dark"></a><br>folds-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/folds-pop-high-contrast.png"><img src="../crates/egui-pop-gallery/tests/snapshots/folds-pop-high-contrast.png" width="200" alt="folds-pop-high-contrast"></a><br>folds-pop-high-contrast</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/folds-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/folds-pop-light.png" width="200" alt="folds-pop-light"></a><br>folds-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/builtins-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/builtins-pop-dark.png" width="200" alt="builtins-pop-dark"></a><br>builtins-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/builtins-pop-dark-compact.png"><img src="../crates/egui-pop-gallery/tests/snapshots/builtins-pop-dark-compact.png" width="200" alt="builtins-pop-dark-compact"></a><br>builtins-pop-dark-compact</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/builtins-pop-high-contrast.png"><img src="../crates/egui-pop-gallery/tests/snapshots/builtins-pop-high-contrast.png" width="200" alt="builtins-pop-high-contrast"></a><br>builtins-pop-high-contrast</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/builtins-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/builtins-pop-light.png" width="200" alt="builtins-pop-light"></a><br>builtins-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/values-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/values-pop-dark.png" width="200" alt="values-pop-dark"></a><br>values-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/values-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/values-pop-light.png" width="200" alt="values-pop-light"></a><br>values-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/menus-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/menus-pop-dark.png" width="200" alt="menus-pop-dark"></a><br>menus-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/menus-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/menus-pop-light.png" width="200" alt="menus-pop-light"></a><br>menus-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/menus-kit-bar.png"><img src="../crates/egui-pop-gallery/tests/snapshots/menus-kit-bar.png" width="200" alt="menus-kit-bar"></a><br>menus-kit-bar</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/menus-compact.png"><img src="../crates/egui-pop-gallery/tests/snapshots/menus-compact.png" width="200" alt="menus-compact"></a><br>menus-compact</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/menus-high-contrast.png"><img src="../crates/egui-pop-gallery/tests/snapshots/menus-high-contrast.png" width="200" alt="menus-high-contrast"></a><br>menus-high-contrast</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/menus-icons-off.png"><img src="../crates/egui-pop-gallery/tests/snapshots/menus-icons-off.png" width="200" alt="menus-icons-off"></a><br>menus-icons-off</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/toolbars-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/toolbars-pop-dark.png" width="200" alt="toolbars-pop-dark"></a><br>toolbars-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/toolbars-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/toolbars-pop-light.png" width="200" alt="toolbars-pop-light"></a><br>toolbars-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/toolbars-compact.png"><img src="../crates/egui-pop-gallery/tests/snapshots/toolbars-compact.png" width="200" alt="toolbars-compact"></a><br>toolbars-compact</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/toolbars-more.png"><img src="../crates/egui-pop-gallery/tests/snapshots/toolbars-more.png" width="200" alt="toolbars-more"></a><br>toolbars-more</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/palette-icons.png"><img src="../crates/egui-pop-gallery/tests/snapshots/palette-icons.png" width="200" alt="palette-icons"></a><br>palette-icons</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/dialogs-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/dialogs-pop-dark.png" width="200" alt="dialogs-pop-dark"></a><br>dialogs-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/dialogs-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/dialogs-pop-light.png" width="200" alt="dialogs-pop-light"></a><br>dialogs-pop-light</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/dialogs-closable-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/dialogs-closable-pop-dark.png" width="200" alt="dialogs-closable-pop-dark"></a><br>dialogs-closable-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/dialogs-closable-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/dialogs-closable-pop-light.png" width="200" alt="dialogs-closable-pop-light"></a><br>dialogs-closable-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/dialogs-movable-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/dialogs-movable-pop-dark.png" width="200" alt="dialogs-movable-pop-dark"></a><br>dialogs-movable-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/dialogs-movable-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/dialogs-movable-pop-light.png" width="200" alt="dialogs-movable-pop-light"></a><br>dialogs-movable-pop-light</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/dialogs-clear-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/dialogs-clear-pop-dark.png" width="200" alt="dialogs-clear-pop-dark"></a><br>dialogs-clear-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/files-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/files-pop-dark.png" width="200" alt="files-pop-dark"></a><br>files-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/files-preview-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/files-preview-pop-dark.png" width="200" alt="files-preview-pop-dark"></a><br>files-preview-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/files-resized-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/files-resized-pop-dark.png" width="200" alt="files-resized-pop-dark"></a><br>files-resized-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/files-save-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/files-save-pop-dark.png" width="200" alt="files-save-pop-dark"></a><br>files-save-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/files-new-folder-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/files-new-folder-pop-dark.png" width="200" alt="files-new-folder-pop-dark"></a><br>files-new-folder-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/files-replace-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/files-replace-pop-dark.png" width="200" alt="files-replace-pop-dark"></a><br>files-replace-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/files-several-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/files-several-pop-dark.png" width="200" alt="files-several-pop-dark"></a><br>files-several-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/files-folder-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/files-folder-pop-dark.png" width="200" alt="files-folder-pop-dark"></a><br>files-folder-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/files-grid-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/files-grid-pop-dark.png" width="200" alt="files-grid-pop-dark"></a><br>files-grid-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/files-sorted-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/files-sorted-pop-dark.png" width="200" alt="files-sorted-pop-dark"></a><br>files-sorted-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/files-breadcrumbs-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/files-breadcrumbs-pop-dark.png" width="200" alt="files-breadcrumbs-pop-dark"></a><br>files-breadcrumbs-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/files-grouped-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/files-grouped-pop-dark.png" width="200" alt="files-grouped-pop-dark"></a><br>files-grouped-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/files-grouped-grid-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/files-grouped-grid-pop-dark.png" width="200" alt="files-grouped-grid-pop-dark"></a><br>files-grouped-grid-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/file-browser-filmstrip-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/file-browser-filmstrip-pop-dark.png" width="200" alt="file-browser-filmstrip-pop-dark"></a><br>file-browser-filmstrip-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/file-browser-columns-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/file-browser-columns-pop-dark.png" width="200" alt="file-browser-columns-pop-dark"></a><br>file-browser-columns-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/file-browser-carousel-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/file-browser-carousel-pop-dark.png" width="200" alt="file-browser-carousel-pop-dark"></a><br>file-browser-carousel-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/file-browser-agenda-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/file-browser-agenda-pop-dark.png" width="200" alt="file-browser-agenda-pop-dark"></a><br>file-browser-agenda-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/file-browser-agenda-months-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/file-browser-agenda-months-pop-dark.png" width="200" alt="file-browser-agenda-months-pop-dark"></a><br>file-browser-agenda-months-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/file-browser-drop-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/file-browser-drop-pop-dark.png" width="200" alt="file-browser-drop-pop-dark"></a><br>file-browser-drop-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/toasts-long-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/toasts-long-pop-dark.png" width="200" alt="toasts-long-pop-dark"></a><br>toasts-long-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/toasts-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/toasts-pop-dark.png" width="200" alt="toasts-pop-dark"></a><br>toasts-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/toasts-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/toasts-pop-light.png" width="200" alt="toasts-pop-light"></a><br>toasts-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/sliders-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/sliders-pop-dark.png" width="200" alt="sliders-pop-dark"></a><br>sliders-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/sliders-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/sliders-pop-light.png" width="200" alt="sliders-pop-light"></a><br>sliders-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/progress-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/progress-pop-dark.png" width="200" alt="progress-pop-dark"></a><br>progress-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/progress-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/progress-pop-light.png" width="200" alt="progress-pop-light"></a><br>progress-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/progress-reduced-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/progress-reduced-pop-dark.png" width="200" alt="progress-reduced-pop-dark"></a><br>progress-reduced-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/inputs-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/inputs-pop-dark.png" width="200" alt="inputs-pop-dark"></a><br>inputs-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/inputs-pop-dark-compact.png"><img src="../crates/egui-pop-gallery/tests/snapshots/inputs-pop-dark-compact.png" width="200" alt="inputs-pop-dark-compact"></a><br>inputs-pop-dark-compact</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/inputs-pop-high-contrast.png"><img src="../crates/egui-pop-gallery/tests/snapshots/inputs-pop-high-contrast.png" width="200" alt="inputs-pop-high-contrast"></a><br>inputs-pop-high-contrast</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/inputs-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/inputs-pop-light.png" width="200" alt="inputs-pop-light"></a><br>inputs-pop-light</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/progress-busy-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/progress-busy-pop-dark.png" width="200" alt="progress-busy-pop-dark"></a><br>progress-busy-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/placeholders-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/placeholders-pop-dark.png" width="200" alt="placeholders-pop-dark"></a><br>placeholders-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/dialogs-kit-square.png"><img src="../crates/egui-pop-gallery/tests/snapshots/dialogs-kit-square.png" width="200" alt="dialogs-kit-square"></a><br>dialogs-kit-square</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/sliders-kit-flat.png"><img src="../crates/egui-pop-gallery/tests/snapshots/sliders-kit-flat.png" width="200" alt="sliders-kit-flat"></a><br>sliders-kit-flat</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/builtins-kit-toggles.png"><img src="../crates/egui-pop-gallery/tests/snapshots/builtins-kit-toggles.png" width="200" alt="builtins-kit-toggles"></a><br>builtins-kit-toggles</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/roles-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/roles-pop-dark.png" width="200" alt="roles-pop-dark"></a><br>roles-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/roles-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/roles-pop-light.png" width="200" alt="roles-pop-light"></a><br>roles-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/scoped-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/scoped-pop-dark.png" width="200" alt="scoped-pop-dark"></a><br>scoped-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/scoped-kit-restyled.png"><img src="../crates/egui-pop-gallery/tests/snapshots/scoped-kit-restyled.png" width="200" alt="scoped-kit-restyled"></a><br>scoped-kit-restyled</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/history-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/history-pop-dark.png" width="200" alt="history-pop-dark"></a><br>history-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/faders-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/faders-pop-dark.png" width="200" alt="faders-pop-dark"></a><br>faders-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/faders-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/faders-pop-light.png" width="200" alt="faders-pop-light"></a><br>faders-pop-light</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/compact-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/compact-pop-dark.png" width="200" alt="compact-pop-dark"></a><br>compact-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/compact-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/compact-pop-light.png" width="200" alt="compact-pop-light"></a><br>compact-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/input-widths-narrow-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/input-widths-narrow-pop-dark.png" width="200" alt="input-widths-narrow-pop-dark"></a><br>input-widths-narrow-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/input-widths-wide-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/input-widths-wide-pop-dark.png" width="200" alt="input-widths-wide-pop-dark"></a><br>input-widths-wide-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/ramps-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/ramps-pop-dark.png" width="200" alt="ramps-pop-dark"></a><br>ramps-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/ramps-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/ramps-pop-light.png" width="200" alt="ramps-pop-light"></a><br>ramps-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/ramps-pop-high-contrast.png"><img src="../crates/egui-pop-gallery/tests/snapshots/ramps-pop-high-contrast.png" width="200" alt="ramps-pop-high-contrast"></a><br>ramps-pop-high-contrast</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/builtins-segmented.png"><img src="../crates/egui-pop-gallery/tests/snapshots/builtins-segmented.png" width="200" alt="builtins-segmented"></a><br>builtins-segmented</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/notes-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/notes-pop-dark.png" width="200" alt="notes-pop-dark"></a><br>notes-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/notices-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/notices-pop-dark.png" width="200" alt="notices-pop-dark"></a><br>notices-pop-dark</td>
  </tr>
</table>

The places panel, as an import window's sources column (and a focused, chosen item, its fill under the focus outline; a place showing a camera's photo in its icon's place; a Library's tree with its indent guides under the pointer, and a compacted chain of folders underlining the one under the pointer):

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/places-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/places-pop-dark.png" width="200" alt="places-pop-dark"></a><br>places-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/places-pop-high-contrast.png"><img src="../crates/egui-pop-gallery/tests/snapshots/places-pop-high-contrast.png" width="200" alt="places-pop-high-contrast"></a><br>places-pop-high-contrast</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/places-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/places-pop-light.png" width="200" alt="places-pop-light"></a><br>places-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/places-focused-chosen-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/places-focused-chosen-pop-dark.png" width="200" alt="places-focused-chosen-pop-dark"></a><br>places-focused-chosen-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/places-focused-chosen-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/places-focused-chosen-pop-light.png" width="200" alt="places-focused-chosen-pop-light"></a><br>places-focused-chosen-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/places-camera-photo.png"><img src="../crates/egui-pop-gallery/tests/snapshots/places-camera-photo.png" width="200" alt="places-camera-photo"></a><br>places-camera-photo</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/places-tree-guides.png"><img src="../crates/egui-pop-gallery/tests/snapshots/places-tree-guides.png" width="200" alt="places-tree-guides"></a><br>places-tree-guides</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/places-tree-segment-hover.png"><img src="../crates/egui-pop-gallery/tests/snapshots/places-tree-segment-hover.png" width="200" alt="places-tree-segment-hover"></a><br>places-tree-segment-hover</td>
  </tr>
</table>

### Data views

The live tree, list items and property rows, lists and tables, charts (and a plot over a
timeline's time: its cursor the playhead, a stepped line, an error band, the range shaded, the
values at the pointer, two million samples decimated per pixel column), a text log (after Rerun's: level chips and a text filter, the rows
at the playhead highlighted, a click moving the playhead, a multi-line body unfolded), and the
photo library (a thumbnail grid
and filmstrip, marks, filter chips, a comparison of one to many images,
a loupe and surveys of two, four and six; a cell's stars
previewing a lower rating over the current one, [Rating stars](rating.md)).

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/tree-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/tree-pop-dark.png" width="200" alt="tree-pop-dark"></a><br>tree-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/table-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/table-pop-dark.png" width="200" alt="table-pop-dark"></a><br>table-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/library-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/library-pop-dark.png" width="200" alt="library-pop-dark"></a><br>library-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/library-compare-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/library-compare-pop-dark.png" width="200" alt="library-compare-pop-dark"></a><br>library-compare-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/library-compare-1-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/library-compare-1-pop-dark.png" width="200" alt="library-compare-1-pop-dark"></a><br>library-compare-1-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/library-compare-2-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/library-compare-2-pop-dark.png" width="200" alt="library-compare-2-pop-dark"></a><br>library-compare-2-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/library-compare-4-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/library-compare-4-pop-dark.png" width="200" alt="library-compare-4-pop-dark"></a><br>library-compare-4-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/library-compare-6-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/library-compare-6-pop-dark.png" width="200" alt="library-compare-6-pop-dark"></a><br>library-compare-6-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/table-kit-rows.png"><img src="../crates/egui-pop-gallery/tests/snapshots/table-kit-rows.png" width="200" alt="table-kit-rows"></a><br>table-kit-rows</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/table-sorted-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/table-sorted-pop-dark.png" width="200" alt="table-sorted-pop-dark"></a><br>table-sorted-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/table-columns-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/table-columns-pop-dark.png" width="200" alt="table-columns-pop-dark"></a><br>table-columns-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/library-kit.png"><img src="../crates/egui-pop-gallery/tests/snapshots/library-kit.png" width="200" alt="library-kit"></a><br>library-kit</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/list-items-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/list-items-pop-dark.png" width="200" alt="list-items-pop-dark"></a><br>list-items-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/plot-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/plot-pop-dark.png" width="200" alt="plot-pop-dark"></a><br>plot-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/plot-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/plot-pop-light.png" width="200" alt="plot-pop-light"></a><br>plot-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/plot-pop-high-contrast.png"><img src="../crates/egui-pop-gallery/tests/snapshots/plot-pop-high-contrast.png" width="200" alt="plot-pop-high-contrast"></a><br>plot-pop-high-contrast</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/plot-time-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/plot-time-pop-dark.png" width="200" alt="plot-time-pop-dark"></a><br>plot-time-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/plot-time-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/plot-time-pop-light.png" width="200" alt="plot-time-pop-light"></a><br>plot-time-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/plot-time-pop-high-contrast.png"><img src="../crates/egui-pop-gallery/tests/snapshots/plot-time-pop-high-contrast.png" width="200" alt="plot-time-pop-high-contrast"></a><br>plot-time-pop-high-contrast</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/plot-time-tooltip-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/plot-time-tooltip-pop-dark.png" width="200" alt="plot-time-tooltip-pop-dark"></a><br>plot-time-tooltip-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/plot-time-large-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/plot-time-large-pop-dark.png" width="200" alt="plot-time-large-pop-dark"></a><br>plot-time-large-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/library-rating-preview-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/library-rating-preview-pop-dark.png" width="200" alt="library-rating-preview-pop-dark"></a><br>library-rating-preview-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/text-log-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/text-log-pop-dark.png" width="200" alt="text-log-pop-dark"></a><br>text-log-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/text-log-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/text-log-pop-light.png" width="200" alt="text-log-pop-light"></a><br>text-log-pop-light</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/text-log-pop-high-contrast.png"><img src="../crates/egui-pop-gallery/tests/snapshots/text-log-pop-high-contrast.png" width="200" alt="text-log-pop-high-contrast"></a><br>text-log-pop-high-contrast</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/text-log-filtered-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/text-log-filtered-pop-dark.png" width="200" alt="text-log-filtered-pop-dark"></a><br>text-log-filtered-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/library-per-row-half-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/library-per-row-half-pop-dark.png" width="200" alt="library-per-row-half-pop-dark"></a><br>library-per-row-half-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/library-fixed-size-narrow-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/library-fixed-size-narrow-pop-dark.png" width="200" alt="library-fixed-size-narrow-pop-dark"></a><br>library-fixed-size-narrow-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/library-fixed-size-full-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/library-fixed-size-full-pop-dark.png" width="200" alt="library-fixed-size-full-pop-dark"></a><br>library-fixed-size-full-pop-dark</td>
  </tr>
</table>

### Timeline

A timeline per time scale (seconds, a timecode at 25 fps, bars and beats at
128 BPM) with markers, cue points and a looping range; then keys on the
track: Up to the Drop, I, two bars, O, and L twice (the speed beside the
playhead). See [Timeline](timeline.md).

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/timeline-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/timeline-pop-dark.png" width="200" alt="timeline-pop-dark"></a><br>timeline-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/timeline-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/timeline-pop-light.png" width="200" alt="timeline-pop-light"></a><br>timeline-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/timeline-keys-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/timeline-keys-pop-dark.png" width="200" alt="timeline-keys-pop-dark"></a><br>timeline-keys-pop-dark</td>
  </tr>
</table>

### Tracks and clips

A 40-second edit at 25 fps: a titles track, two video tracks and two audio
tracks, their clips drawn by the page's painter (pretend thumbnails and a
waveform); then keys on a clip. See [Timeline](timeline.md#tracks-and-clips).

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/tracks-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/tracks-pop-dark.png" width="200" alt="tracks-pop-dark"></a><br>tracks-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/tracks-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/tracks-pop-light.png" width="200" alt="tracks-pop-light"></a><br>tracks-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/tracks-keys-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/tracks-keys-pop-dark.png" width="200" alt="tracks-keys-pop-dark"></a><br>tracks-keys-pop-dark</td>
  </tr>
</table>

### DJ decks

Two decks on bars and beats, at 128 and 124 BPM: a pretend waveform
under a beat grid drawn by the page's clip painter, coloured hot cues,
a loop, the pitch fader and Sync; then keys on deck B: S, 3, a bar on,
3, `[` twice, Shift+4 and L; then deck B's waveform dragged (the
playhead fixed in the middle, the song moving under it), the wheel
stepping by beats, Play and a nudge. See [Timeline](timeline.md#the-gallery).

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/dj-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/dj-pop-dark.png" width="200" alt="dj-pop-dark"></a><br>dj-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/dj-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/dj-pop-light.png" width="200" alt="dj-pop-light"></a><br>dj-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/dj-keys-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/dj-keys-pop-dark.png" width="200" alt="dj-keys-pop-dark"></a><br>dj-keys-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/dj-drag-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/dj-drag-pop-dark.png" width="200" alt="dj-drag-pop-dark"></a><br>dj-drag-pop-dark</td>
  </tr>
</table>

### Video editor

A minute at 25 fps: a pretend program monitor showing the frame under
the playhead, a titles track, two video tracks and two audio tracks;
then Ctrl+K at the playhead (every clip there split), Shift+Delete on a
half (its gap closed), Ctrl+Z and Ctrl+Y, an agent's split, O and L
twice; then the transport row under the monitor (go to end, step
back, go to start, step forward, play backward, stop, play, pause,
loop), its tooltip naming the key. See [Timeline](timeline.md#transport).

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/editor-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/editor-pop-dark.png" width="200" alt="editor-pop-dark"></a><br>editor-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/editor-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/editor-pop-light.png" width="200" alt="editor-pop-light"></a><br>editor-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/editor-keys-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/editor-keys-pop-dark.png" width="200" alt="editor-keys-pop-dark"></a><br>editor-keys-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/editor-transport-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/editor-transport-pop-dark.png" width="200" alt="editor-transport-pop-dark"></a><br>editor-transport-pop-dark</td>
  </tr>
</table>

### Editors

The text editor, the code editor and the terminal.

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/text-editor-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/text-editor-pop-dark.png" width="200" alt="text-editor-pop-dark"></a><br>text-editor-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/code-editor-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/code-editor-pop-dark.png" width="200" alt="code-editor-pop-dark"></a><br>code-editor-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/terminal-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/terminal-pop-dark.png" width="200" alt="terminal-pop-dark"></a><br>terminal-pop-dark</td>
  </tr>
</table>

### Images

The tiled image viewport, its zoom control and navigator, images,
curves and colour wheels, cursors and the loupe, the node graph editor,
the display, a preview dialog (a custom dialog holding a viewport), and
labels over a bright and a dark image.

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/viewport-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/viewport-pop-dark.png" width="200" alt="viewport-pop-dark"></a><br>viewport-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/navigator-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/navigator-pop-dark.png" width="200" alt="navigator-pop-dark"></a><br>navigator-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/images-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/images-pop-dark.png" width="200" alt="images-pop-dark"></a><br>images-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/display-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/display-pop-dark.png" width="200" alt="display-pop-dark"></a><br>display-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/grading-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/grading-pop-dark.png" width="200" alt="grading-pop-dark"></a><br>grading-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/grading-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/grading-pop-light.png" width="200" alt="grading-pop-light"></a><br>grading-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/cursors-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/cursors-pop-dark.png" width="200" alt="cursors-pop-dark"></a><br>cursors-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/cursors-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/cursors-pop-light.png" width="200" alt="cursors-pop-light"></a><br>cursors-pop-light</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/node-graph-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/node-graph-pop-dark.png" width="200" alt="node-graph-pop-dark"></a><br>node-graph-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/node-graph-detail-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/node-graph-detail-pop-dark.png" width="200" alt="node-graph-detail-pop-dark"></a><br>node-graph-detail-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/node-graph-orthogonal-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/node-graph-orthogonal-pop-dark.png" width="200" alt="node-graph-orthogonal-pop-dark"></a><br>node-graph-orthogonal-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/node-graph-wire-hover-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/node-graph-wire-hover-pop-dark.png" width="200" alt="node-graph-wire-hover-pop-dark"></a><br>node-graph-wire-hover-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/node-graph-wire-selected-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/node-graph-wire-selected-pop-dark.png" width="200" alt="node-graph-wire-selected-pop-dark"></a><br>node-graph-wire-selected-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/node-graph-zoom-menu-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/node-graph-zoom-menu-pop-dark.png" width="200" alt="node-graph-zoom-menu-pop-dark"></a><br>node-graph-zoom-menu-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/preview-dialog-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/preview-dialog-pop-dark.png" width="200" alt="preview-dialog-pop-dark"></a><br>preview-dialog-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/viewport-labels-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/viewport-labels-pop-dark.png" width="200" alt="viewport-labels-pop-dark"></a><br>viewport-labels-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/viewport-labels-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/viewport-labels-pop-light.png" width="200" alt="viewport-labels-pop-light"></a><br>viewport-labels-pop-light</td>
  </tr>
</table>

### Layout

Zones and blocks, the workbench, the layout controls, slot regions, palettes, arrangements, the context stack, the clipboard, links, the viewer, strips and the window frame.

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/zones-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/zones-pop-dark.png" width="200" alt="zones-pop-dark"></a><br>zones-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/workbench-detached-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/workbench-detached-pop-dark.png" width="200" alt="workbench-detached-pop-dark"></a><br>workbench-detached-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/workbench-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/workbench-pop-dark.png" width="200" alt="workbench-pop-dark"></a><br>workbench-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/workbench-folded-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/workbench-folded-pop-dark.png" width="200" alt="workbench-folded-pop-dark"></a><br>workbench-folded-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/workbench-over-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/workbench-over-pop-dark.png" width="200" alt="workbench-over-pop-dark"></a><br>workbench-over-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/workbench-kit-underline.png"><img src="../crates/egui-pop-gallery/tests/snapshots/workbench-kit-underline.png" width="200" alt="workbench-kit-underline"></a><br>workbench-kit-underline</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/arrangements-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/arrangements-pop-dark.png" width="200" alt="arrangements-pop-dark"></a><br>arrangements-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/strips-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/strips-pop-dark.png" width="200" alt="strips-pop-dark"></a><br>strips-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/frame-own-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/frame-own-pop-dark.png" width="200" alt="frame-own-pop-dark"></a><br>frame-own-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/frame-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/frame-pop-dark.png" width="200" alt="frame-pop-dark"></a><br>frame-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/frame-kit-title-start.png"><img src="../crates/egui-pop-gallery/tests/snapshots/frame-kit-title-start.png" width="200" alt="frame-kit-title-start"></a><br>frame-kit-title-start</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/frame-kit-macos.png"><img src="../crates/egui-pop-gallery/tests/snapshots/frame-kit-macos.png" width="200" alt="frame-kit-macos"></a><br>frame-kit-macos</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/palettes-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/palettes-pop-dark.png" width="200" alt="palettes-pop-dark"></a><br>palettes-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/contexts-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/contexts-pop-dark.png" width="200" alt="contexts-pop-dark"></a><br>contexts-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/palettes-kit-band.png"><img src="../crates/egui-pop-gallery/tests/snapshots/palettes-kit-band.png" width="200" alt="palettes-kit-band"></a><br>palettes-kit-band</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/frame-full-screen-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/frame-full-screen-pop-dark.png" width="200" alt="frame-full-screen-pop-dark"></a><br>frame-full-screen-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/workbench-drag-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/workbench-drag-pop-dark.png" width="200" alt="workbench-drag-pop-dark"></a><br>workbench-drag-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/clipboard-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/clipboard-pop-dark.png" width="200" alt="clipboard-pop-dark"></a><br>clipboard-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/strips-popover-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/strips-popover-pop-dark.png" width="200" alt="strips-popover-pop-dark"></a><br>strips-popover-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/strips-card-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/strips-card-pop-dark.png" width="200" alt="strips-card-pop-dark"></a><br>strips-card-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/layout-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/layout-pop-dark.png" width="200" alt="layout-pop-dark"></a><br>layout-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/layout-menu-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/layout-menu-pop-dark.png" width="200" alt="layout-menu-pop-dark"></a><br>layout-menu-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/links-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/links-pop-dark.png" width="200" alt="links-pop-dark"></a><br>links-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/viewer-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/viewer-pop-dark.png" width="200" alt="viewer-pop-dark"></a><br>viewer-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/viewer-html-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/viewer-html-pop-dark.png" width="200" alt="viewer-html-pop-dark"></a><br>viewer-html-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/page-short-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/page-short-pop-dark.png" width="200" alt="page-short-pop-dark"></a><br>page-short-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/workbench-zone-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/workbench-zone-pop-dark.png" width="200" alt="workbench-zone-pop-dark"></a><br>workbench-zone-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/workbench-grid-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/workbench-grid-pop-dark.png" width="200" alt="workbench-grid-pop-dark"></a><br>workbench-grid-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/workbench-detached-drop-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/workbench-detached-drop-pop-dark.png" width="200" alt="workbench-detached-drop-pop-dark"></a><br>workbench-detached-drop-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/palette-panel-menu-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/palette-panel-menu-pop-dark.png" width="200" alt="palette-panel-menu-pop-dark"></a><br>palette-panel-menu-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/palettes-drag-hint-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/palettes-drag-hint-pop-dark.png" width="200" alt="palettes-drag-hint-pop-dark"></a><br>palettes-drag-hint-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/frame-edge-active-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/frame-edge-active-pop-dark.png" width="200" alt="frame-edge-active-pop-dark"></a><br>frame-edge-active-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/frame-edge-inactive-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/frame-edge-inactive-pop-dark.png" width="200" alt="frame-edge-inactive-pop-dark"></a><br>frame-edge-inactive-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/frame-edge-maximized-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/frame-edge-maximized-pop-dark.png" width="200" alt="frame-edge-maximized-pop-dark"></a><br>frame-edge-maximized-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/frame-edge-rounded-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/frame-edge-rounded-pop-dark.png" width="200" alt="frame-edge-rounded-pop-dark"></a><br>frame-edge-rounded-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/workbench-empty-centre-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/workbench-empty-centre-pop-dark.png" width="200" alt="workbench-empty-centre-pop-dark"></a><br>workbench-empty-centre-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/regions-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/regions-pop-dark.png" width="200" alt="regions-pop-dark"></a><br>regions-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/window-workbench-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/window-workbench-pop-dark.png" width="200" alt="window-workbench-pop-dark"></a><br>window-workbench-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/window-workbench-folded-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/window-workbench-folded-pop-dark.png" width="200" alt="window-workbench-folded-pop-dark"></a><br>window-workbench-folded-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/window-workbench-flyout-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/window-workbench-flyout-pop-dark.png" width="200" alt="window-workbench-flyout-pop-dark"></a><br>window-workbench-flyout-pop-dark</td>
  </tr>
</table>

### The page list

The gallery's side bar: every page in the light and the dark theme, in a
short window, with a group folded, and filtered. Every other shot veils
the list, so a page added to the gallery changes only these.

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/pages-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/pages-pop-dark.png" width="200" alt="pages-pop-dark"></a><br>pages-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/pages-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/pages-pop-light.png" width="200" alt="pages-pop-light"></a><br>pages-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/pages-short-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/pages-short-pop-dark.png" width="200" alt="pages-short-pop-dark"></a><br>pages-short-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/pages-folded-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/pages-folded-pop-dark.png" width="200" alt="pages-folded-pop-dark"></a><br>pages-folded-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/pages-filtered-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/pages-filtered-pop-dark.png" width="200" alt="pages-filtered-pop-dark"></a><br>pages-filtered-pop-dark</td>
  </tr>
</table>

### The bars

The gallery's own bars around a page: the top bar, the side bar (its
list veiled) and the status bar, per theme and in the compact density,
and one picture of the whole window. Every other shot is cut to what it
tests (a page's to the page and its playground), so a change to a bar
changes only these.

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/chrome-top-bar-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/chrome-top-bar-pop-dark.png" width="200" alt="chrome-top-bar-pop-dark"></a><br>chrome-top-bar-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/chrome-side-bar-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/chrome-side-bar-pop-dark.png" width="200" alt="chrome-side-bar-pop-dark"></a><br>chrome-side-bar-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/chrome-status-bar-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/chrome-status-bar-pop-dark.png" width="200" alt="chrome-status-bar-pop-dark"></a><br>chrome-status-bar-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/chrome-top-bar-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/chrome-top-bar-pop-light.png" width="200" alt="chrome-top-bar-pop-light"></a><br>chrome-top-bar-pop-light</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/chrome-side-bar-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/chrome-side-bar-pop-light.png" width="200" alt="chrome-side-bar-pop-light"></a><br>chrome-side-bar-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/chrome-status-bar-pop-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/chrome-status-bar-pop-light.png" width="200" alt="chrome-status-bar-pop-light"></a><br>chrome-status-bar-pop-light</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/chrome-top-bar-pop-high-contrast.png"><img src="../crates/egui-pop-gallery/tests/snapshots/chrome-top-bar-pop-high-contrast.png" width="200" alt="chrome-top-bar-pop-high-contrast"></a><br>chrome-top-bar-pop-high-contrast</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/chrome-side-bar-pop-high-contrast.png"><img src="../crates/egui-pop-gallery/tests/snapshots/chrome-side-bar-pop-high-contrast.png" width="200" alt="chrome-side-bar-pop-high-contrast"></a><br>chrome-side-bar-pop-high-contrast</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/chrome-status-bar-pop-high-contrast.png"><img src="../crates/egui-pop-gallery/tests/snapshots/chrome-status-bar-pop-high-contrast.png" width="200" alt="chrome-status-bar-pop-high-contrast"></a><br>chrome-status-bar-pop-high-contrast</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/chrome-top-bar-pop-dark-compact.png"><img src="../crates/egui-pop-gallery/tests/snapshots/chrome-top-bar-pop-dark-compact.png" width="200" alt="chrome-top-bar-pop-dark-compact"></a><br>chrome-top-bar-pop-dark-compact</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/chrome-side-bar-pop-dark-compact.png"><img src="../crates/egui-pop-gallery/tests/snapshots/chrome-side-bar-pop-dark-compact.png" width="200" alt="chrome-side-bar-pop-dark-compact"></a><br>chrome-side-bar-pop-dark-compact</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/chrome-status-bar-pop-dark-compact.png"><img src="../crates/egui-pop-gallery/tests/snapshots/chrome-status-bar-pop-dark-compact.png" width="200" alt="chrome-status-bar-pop-dark-compact"></a><br>chrome-status-bar-pop-dark-compact</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/chrome-window-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/chrome-window-pop-dark.png" width="200" alt="chrome-window-pop-dark"></a><br>chrome-window-pop-dark</td>
  </tr>
</table>

### Application services

Settings, the Settings app (generated pages, a manifest's section, value scopes, the search), shortcuts, pointer gesture profiles, tips, About (the page and its dialog), platform services, translations, the developer tools (with the inspect mode's dialog), and the jobs centre (drawn narrow as a side navigator; a job's log console open, in the page and in the status bar's popover; the application's row sources, filtered by source and state; as the Jobs panel's table, a row selected, repeated runs folded with their count, and narrow with its columns folded).

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/jobs-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/jobs-pop-dark.png" width="200" alt="jobs-pop-dark"></a><br>jobs-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/jobs-popover-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/jobs-popover-pop-dark.png" width="200" alt="jobs-popover-pop-dark"></a><br>jobs-popover-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/settings-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/settings-pop-dark.png" width="200" alt="settings-pop-dark"></a><br>settings-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/settings-window-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/settings-window-pop-dark.png" width="200" alt="settings-window-pop-dark"></a><br>settings-window-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/shortcuts-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/shortcuts-pop-dark.png" width="200" alt="shortcuts-pop-dark"></a><br>shortcuts-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/debug-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/debug-pop-dark.png" width="200" alt="debug-pop-dark"></a><br>debug-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/devtools-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/devtools-pop-dark.png" width="200" alt="devtools-pop-dark"></a><br>devtools-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/tips-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/tips-pop-dark.png" width="200" alt="tips-pop-dark"></a><br>tips-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/pointer-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/pointer-pop-dark.png" width="200" alt="pointer-pop-dark"></a><br>pointer-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/about-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/about-pop-dark.png" width="200" alt="about-pop-dark"></a><br>about-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/about-dialog-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/about-dialog-pop-dark.png" width="200" alt="about-dialog-pop-dark"></a><br>about-dialog-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/inspect-dialog-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/inspect-dialog-pop-dark.png" width="200" alt="inspect-dialog-pop-dark"></a><br>inspect-dialog-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/admin-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/admin-pop-dark.png" width="200" alt="admin-pop-dark"></a><br>admin-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/admin-manifest-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/admin-manifest-pop-dark.png" width="200" alt="admin-manifest-pop-dark"></a><br>admin-manifest-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/admin-search-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/admin-search-pop-dark.png" width="200" alt="admin-search-pop-dark"></a><br>admin-search-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/admin-records-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/admin-records-pop-dark.png" width="200" alt="admin-records-pop-dark"></a><br>admin-records-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/admin-confirm-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/admin-confirm-pop-dark.png" width="200" alt="admin-confirm-pop-dark"></a><br>admin-confirm-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/admin-shortcuts-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/admin-shortcuts-pop-dark.png" width="200" alt="admin-shortcuts-pop-dark"></a><br>admin-shortcuts-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/admin-wizard-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/admin-wizard-pop-dark.png" width="200" alt="admin-wizard-pop-dark"></a><br>admin-wizard-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/admin-wizard-summary-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/admin-wizard-summary-pop-dark.png" width="200" alt="admin-wizard-summary-pop-dark"></a><br>admin-wizard-summary-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/admin-import-diff-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/admin-import-diff-pop-dark.png" width="200" alt="admin-import-diff-pop-dark"></a><br>admin-import-diff-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/admin-agents-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/admin-agents-pop-dark.png" width="200" alt="admin-agents-pop-dark"></a><br>admin-agents-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/jobs-sources-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/jobs-sources-pop-dark.png" width="200" alt="jobs-sources-pop-dark"></a><br>jobs-sources-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/admin-detail-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/admin-detail-pop-dark.png" width="200" alt="admin-detail-pop-dark"></a><br>admin-detail-pop-dark</td>
  </tr>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/jobs-narrow-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/jobs-narrow-pop-dark.png" width="200" alt="jobs-narrow-pop-dark"></a><br>jobs-narrow-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/jobs-table-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/jobs-table-pop-dark.png" width="200" alt="jobs-table-pop-dark"></a><br>jobs-table-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/jobs-table-narrow-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/jobs-table-narrow-pop-dark.png" width="200" alt="jobs-table-narrow-pop-dark"></a><br>jobs-table-narrow-pop-dark</td>
  </tr>
</table>

### Drops on a detached window

A tab dragged over a detached panel's window: its drop frame where the window sees the pointer, and the outline every window that may take the tab gets where the system hides window positions (Wayland).

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/window-drop-frame-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/window-drop-frame-pop-dark.png" width="200" alt="window-drop-frame-pop-dark"></a><br>window-drop-frame-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/window-drop-outline-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/window-drop-outline-pop-dark.png" width="200" alt="window-drop-outline-pop-dark"></a><br>window-drop-outline-pop-dark</td>
  </tr>
</table>

### Drag ghosts

The ghost a drag carries under the pointer, from the kit: a photo's thumbnail alone, a stack of several with their count, objects by their icon and name, each with the verdict of the target it would hover (add, move, copy, tag, link, or refused).

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/drag-ghosts-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/drag-ghosts-pop-dark.png" width="200" alt="drag-ghosts-pop-dark"></a><br>drag-ghosts-pop-dark</td>
  </tr>
</table>

### A panel's state

A panel whose content is not current (`pop.panel.state`, [the workbench](workbench.md#a-panels-state)): updating, dimmed with the busy mark on its corner and its tab once the delay passed; failed, with the failed mark.

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/panel-state-updating-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/panel-state-updating-pop-dark.png" width="200" alt="panel-state-updating-pop-dark"></a><br>panel-state-updating-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/panel-state-failed-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/panel-state-failed-pop-dark.png" width="200" alt="panel-state-failed-pop-dark"></a><br>panel-state-failed-pop-dark</td>
  </tr>
</table>

### A panel's kind

A panel that edits (`PanelKind::Control` or `Mixed`, [the workbench](workbench.md#a-panels-kind)): the edits mark on its tab (Properties), and after its floating palette's title (the toolbox); a view panel carries none.

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/panel-kind-tab-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/panel-kind-tab-pop-dark.png" width="200" alt="panel-kind-tab-pop-dark"></a><br>panel-kind-tab-pop-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/panel-kind-palette-pop-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/panel-kind-palette-pop-dark.png" width="200" alt="panel-kind-palette-pop-dark"></a><br>panel-kind-palette-pop-dark</td>
  </tr>
</table>

### Examples

The `rerun_like` example, a whole application ([A Rerun-like viewer](rerun-like.md)), in its two kits.

<table>
  <tr>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/rerun-like-dark.png"><img src="../crates/egui-pop-gallery/tests/snapshots/rerun-like-dark.png" width="200" alt="rerun-like-dark"></a><br>rerun-like-dark</td>
    <td align="center"><a href="../crates/egui-pop-gallery/tests/snapshots/rerun-like-light.png"><img src="../crates/egui-pop-gallery/tests/snapshots/rerun-like-light.png" width="200" alt="rerun-like-light"></a><br>rerun-like-light</td>
  </tr>
</table>

No snapshot yet: `platform`, `i18n`.
