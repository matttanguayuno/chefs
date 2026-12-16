# Ladle: handoff brief

Goal: a FerroUI (Rust) recipe app that matches the screens and behaviour of
[Uno Chefs](https://github.com/unoplatform/uno.chefs), under its own identity.

## Status

- Done: `Cargo.toml`, the font files, this brief. `src/main.rs` is a stub.
- Not done: all application code, data, artwork and tests.
- **Not verified:** the project has never compiled. The first build ran out of memory (8 GB
  machine, two copies of `ferroui-base` compiling at once, about 3 GB each). The manifest was then
  changed (`resolver = "1"`, `debug = false`) to try to compile that crate once; the second build
  was stopped part-way, so whether that works is unknown. If memory is short, use `cargo build -j1`.
  If memory is not a problem, going back to the default resolver is fine.

Sources read: Uno Chefs at `4e476dfb64ba5b317135595a1f7a33cc60e0f057`, FerroUI at
`c53102e4fe2a33289be4e124caf21b76b517af63` (0.6.0 is the current release on crates.io).

## Ground rules

- Uno Chefs' code is Apache-2.0: keep attribution in the README and ship the license text.
  Its license does not grant rights to the Uno name or logo.
- Own name (working title "Ladle"), palette, icons, artwork, recipe content and interface copy.
  Do not bring over Uno's images, videos, `AppData` text or marketing strings.
- Suggested look: deep pine green, mustard accent, beet for favourites, cool pale background, and a
  real dark theme. Bricolage Grotesque for headings, Figtree for text (both OFL, in `assets/fonts`,
  converted from the Latin subset of Fontsource with their name tables normalised).

## Screens and behaviour

| Route | What it does |
|---|---|
| Welcome | 3 pages, Previous / Next / Skip, ends at Login |
| Login | Username and password; enabled only when both are non-blank; mocked sign-in; link to Register. Original also has Apple and Google buttons, both mocked |
| Register | Username, email, password; then Main |
| Main | Tabs Home, Search, Favorites: bottom bar when narrow, 120 px left rail when wide |
| Home | Trending, categories with counts, recently added (7 newest), popular contributors, "near me"; "View all" opens Search with a Popular or Recent filter; a category opens Search filtered |
| Search | Live search on recipe name or category name, result count, filters, clear filters, last 3 searches, recommended (4 random), from chefs (4 random), empty state |
| Filters | Group (popular, trending, recent), category, time, skill, serves 1 to 5; each single-or-none; Reset and Apply |
| Recipe | Time, difficulty, calories, author; tabs Ingredients, Steps, Reviews, Nutrition (chart); favourite, share, like / dislike a review, start cooking |
| Live cooking | One step at a time with Back / Next / Done, then a completion view with Previous and Favorite (Favorite returns to Home and clears the back stack) |
| Favorites | Tabs All Recipes and My Cookbooks, each with an empty state |
| Cookbook | Its recipes, Edit |
| Create / update cookbook | Name plus a multi-select of *favourited* recipes (paged by 20); needs a name and at least one recipe, otherwise an error dialog |
| Notifications | All / Unread / Read, grouped Today / Yesterday / Older |
| Profile | Own or another user's: counts and recipes; Settings |
| Settings | Name, email, phone; notifications switch; theme System / Light / Dark |
| Map | Contributors near me |

Notifications, Filters, Profile, Settings and the cookbook editor open as drawers or sheets over
the page, not as full pages.

Rules worth keeping exactly:

- Time filter is strictly less than 15, 30 or 60 minutes. All set filters must match. The group
  chooses the starting list; text and the other filters narrow it.
- Search history keeps one entry while a term is being typed: the newest entry is replaced when the
  new text contains it or is contained in it.
- A favourite, a review vote or a cookbook edit shows everywhere at once. The original sends entity
  messages; shared signals do this here.
- In the original, "Older" notifications compare against now minus 24 hours, so one can appear
  under both Yesterday and Older. Compare calendar dates instead.

Planned differences: step videos become illustrations plus a working step timer; the live map
becomes a drawn one; share copies text to the clipboard; a generic guest sign-in replaces the Apple
and Google buttons.

## Suggested architecture

- `model.rs`: domain types, `SearchFilter::matches`, history rule, notification grouping. No UI.
- `data.rs`: catalogue from embedded JSON (`serde`), so an API can replace it later.
- `store.rs`: a `Copy` struct of signals (route stack, drawer, dialog, favourites, votes,
  cookbooks, user, filter, term, theme, window width) with the operations on them.
- `settings.rs`: saves theme, notification switch and search history as JSON.
- `theme.rs`, `ui.rs`: palette, fonts, buttons, chips, cards. `pages/*`: one file per screen.
- Use a typed `Route` enum in a signal rather than the crate's string router, so drawers outside
  the page can navigate too. Give each page a `key` per route.

## FerroUI notes (read from the 0.6.0 sources, not yet exercised)

- Start with `docs/declarative-ui.md`, then `samples/TodoMvc` and `samples/ReactiveDemoComponents`.
  `#[component(rerender)]` plus `rsx!` is the style to follow; `use ferroui_view::prelude::*`.
- `Signal` is `Copy` and `PartialEq`. Use `batch` for several writes. Hooks run in a fixed order.
- Keep templates and `transitions([..])` in `use_hook`, or each run sets them again.
- `launch_themed(theme, view, started)` takes no font setup. For embedded fonts use
  `AppBuilder::configure::<Application>().use_platform_detect().configure_fonts(..)` with
  `register_assets` and `EmbeddedFontCollection`, then `launch_themed_with_builder` if exported, or
  `builder.start` as the Material variant of the `rsx` template does. Model the font code on
  `src/FerroUI.Themes.Material/fonts.rs`.
- Accent colours: `FluentTheme::palettes()` with `ColorPaletteResources::set_accent` per variant.
- Theme switch: `Application::set_requested_theme_variant`; `use_theme_variant()` reads the result.
- One `control_theme::<Button>()` with a `Border` template covers every button; style hover,
  pressed, focus and disabled there. Set automation names on icon-only buttons.
- Images: `ferroui_view::embedded_image(include_bytes!(..))`.
- Timer: `DispatcherTimer::run(action, interval, priority)`; dropping the guard stops it.
- Clipboard: `TopLevel::get_top_level(..)`, `.clipboard()`, then `set_text_async`.
- Window width: `on_changed(Visual::bounds_property(), ..)` on the root.

## Verify

- Unit tests for the rules above; scenario tests as in `samples/TodoMvc/tests.rs`
  (`ferroui-controls` feature `testing`).
- Screenshots of every screen, narrow and wide, light and dark: `samples/TodoMvc/shots.rs` renders
  a window to PNG with `RenderTargetBitmap`.

## First prompt for Claude Code

> Read HANDOFF.md. Clone FerroUI and Uno Chefs next to this folder for reference. First get the stub
> to compile with the FerroUI dependencies and open an empty window with the embedded fonts. Then
> build the model with tests, the store, and the screens in the order of the table, taking a
> screenshot of each as you go.
