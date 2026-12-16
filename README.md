# Ladle

A recipe app for desktop, written in Rust with [FerroUI](https://github.com/wieslawsoltes/FerroUI) 0.6.
It follows the screens and behaviour of [Uno Chefs](https://github.com/unoplatform/uno.chefs) under its
own name, palette, icons, artwork and recipes.

| Wide | Narrow |
|---|---|
| ![Home](docs/screenshots/05-home-wide-light.png) | ![Home](docs/screenshots/05-home-narrow-light.png) |
| ![Recipe](docs/screenshots/10-recipe-wide-light.png) | ![Nutrition, dark](docs/screenshots/12-recipe-nutrition-narrow-dark.png) |
| ![Cooking, dark](docs/screenshots/13-cooking-wide-dark.png) | ![Filters](docs/screenshots/09-filters-narrow-light.png) |
| ![Cookbooks](docs/screenshots/16-cookbooks-wide-light.png) | ![Map](docs/screenshots/24-map-narrow-light.png) |

## Run it

```bash
cargo run
```

Linux needs the usual X11 or Wayland libraries and fontconfig. The first build compiles FerroUI and
downloads a prebuilt Skia; it takes a few minutes.

## What it does

- **Welcome**: three pages with Previous, Next and Skip, then Login.
- **Login / Register**: mocked sign-in, enabled only when the fields are filled; "Continue as guest".
- **Main**: Home, Search and Favorites, with a bottom bar below 720 px and a 120 px rail above it.
- **Home**: trending, categories with counts, recently added (7 newest), popular cooks, cooks near you.
  "View all" and a category open Search already filtered.
- **Search**: live search on recipe or category name, result count, filters, clear filters, the last
  three searches, four recommended and four from popular cooks, empty state.
- **Filters**: show (popular, trending, recent), category, time, skill, serves; each single-or-none.
- **Recipe**: time, skill, calories, serves, author; Ingredients, Steps, Reviews (like or dislike) and
  a Nutrition chart; favourite; Share copies the recipe as text.
- **Live cooking**: one step at a time with its own timer, then a finish view; Favorite returns Home
  and clears the back stack.
- **Favorites**: all favourites, and cookbooks made from them; a cookbook needs a name and a recipe.
- **Notifications** (All / Unread / Read, grouped Today / Yesterday / Older), **Profile**, **Settings**
  (details, notifications switch, System / Light / Dark) and the **cookbook editor** open as drawers
  when wide and sheets when narrow.
- **Map**: cooks near you on a drawn map.

A favourite, a vote or a cookbook edit shows on every screen at once: the state is one struct of
signals (`src/store.rs`). Theme, the notifications switch and search history are saved as JSON in the
user's configuration folder.

### Where it differs from Uno Chefs on purpose

- Step videos are replaced by drawn illustrations and a working step timer.
- The live map is a drawn one.
- Share copies text to the clipboard.
- A guest sign-in replaces the Apple and Google buttons.
- Notifications group by calendar date, so none shows under both Yesterday and Older.
- The Serves filter's last option is 5+, because some recipes serve 6 to 12.

## Layout of the code

| File | What |
|---|---|
| `src/model.rs` | Domain types and rules: search filter, history, notification groups, cookbook checks, votes |
| `src/data.rs` | The catalogue from `assets/data/catalogue.json` (made by `tools/gen_catalogue.py`) |
| `src/store.rs` | Application state and its operations |
| `src/settings.rs` | Saved settings |
| `src/theme.rs`, `src/ui.rs`, `src/icons.rs`, `src/fonts.rs` | Palette, building blocks, icons, embedded fonts |
| `src/app.rs`, `src/pages/*` | The root with sheet, dialog and toast, and one file per screen |
| `src/tests.rs` | Scenario tests that drive the mounted app by control name |
| `src/shots.rs` | Screenshot run |

## Tests and screenshots

```bash
cargo test
```

```bash
LADLE_SHOTS=shots LADLE_SEED=7 cargo run
```

The second walks 24 scenes at a narrow and a wide size in light and dark and writes the PNGs to
`shots/`. `LADLE_SCENES=home,recipe`, `LADLE_SIZES=narrow` and `LADLE_THEMES=dark` narrow it down.
On a machine without a display, prefix it with `xvfb-run -a`.

## Credits and licences

- Ladle's code is under the Apache License 2.0 (`LICENSE`).
- The screens and behaviour follow [Uno Chefs](https://github.com/unoplatform/uno.chefs) by the Uno
  Platform team, Apache-2.0; its licence text is in `LICENSE-uno-chefs.md`. No Uno Chefs images,
  videos, data or copy are included, and Ladle is not affiliated with or endorsed by Uno Platform.
- Fonts: Bricolage Grotesque and Figtree, SIL Open Font License (`assets/fonts/OFL-*.txt`).
- Recipes, cooks, icons and illustrations are original to this project.
