# Chefs

[Uno Chefs](https://github.com/unoplatform/uno.chefs), the Uno Platform's recipe sample, rebuilt as a
desktop app in Rust with [FerroUI](https://github.com/wieslawsoltes/FerroUI) 0.6. It uses Uno Chefs'
own recipes, cooks, pictures, colours, icons, text, layouts and behaviour.

| Wide | Narrow |
|---|---|
| ![Home](docs/screenshots/05-home-wide-light.png) | ![Home](docs/screenshots/05-home-narrow-light.png) |
| ![Recipe](docs/screenshots/10-recipe-wide-light.png) | ![Nutrition, dark](docs/screenshots/13-recipe-nutrition-narrow-dark.png) |
| ![Live cooking, dark](docs/screenshots/14-cooking-wide-dark.png) | ![Filters](docs/screenshots/09-filters-narrow-light.png) |
| ![Cookbooks](docs/screenshots/17-cookbooks-wide-light.png) | ![Login](docs/screenshots/03-login-narrow-light.png) |

## Run it

```bash
cargo run --release
```

Linux needs the usual X11 or Wayland libraries and fontconfig. The first build compiles FerroUI and
downloads a prebuilt Skia; it takes a few minutes.

## What it does

The same screens as Uno Chefs, with the same rules:

- **Welcome** (3 pages, Previous / Next / Skip), **Login** (enabled once both fields are filled; Apple,
  Google and Sign Up are mocked and sign in as James Bondi, as in Uno) and **Register**.
- **Main**: Home, Search and Favorites, with a bottom tab bar below 800 px and a 120 px rail above.
  Recipe, Live Cooking, Cookbook, the cookbook editor and Near me open inside it.
- **Home**: Trending Now (first 10), Categories with counts, Recently Added (7 newest), Popular
  Contributors; "View all" opens Search on Popular or Recent, a category opens it filtered.
- **Search** and **Filters** (group, cooking time, skill level, serves 1–5; applied on "Apply filter").
- **Recipe**: the facts card, Ingredients, Steps, Reviews (thumbs up / down) and Nutrition (donut and
  bars), favourite, Start Cooking!
- **Live cooking**: steps with their ingredients, pips, Back / Next / Done!, then Hurray! with a
  5-star rating, Previous and Favorite (which goes Home).
- **Favorites**: All Recipes and My Cookbooks; a cookbook needs a name and a recipe, or Uno's error
  dialog shows.
- **Notifications**, **Profile** and **Settings** open in Uno's drawer: from the right at 66% (33%
  past 1080 px) when wide, full screen when narrow.

### Where it differs from Uno Chefs

- **No video**: Live Cooking shows the recipe's picture with a play mark where Uno plays its cooking
  video. FerroUI's video control needs GStreamer on Linux, which this build avoids.
- **No map tiles**: Near me draws a plain street plan under Uno's three pins and callouts, placed by
  the same coordinates; Uno shows Bing road tiles through Mapsui.
- **Share does nothing**: Uno opens the system share sheet, which a desktop window does not have.
- **Controls**: text boxes, the check box, the switch and the combo box are FerroUI's Material theme
  with Uno's colours, so they look Material 3 rather than exactly Uno Material.
- Review thumbs use Uno's icons; Uno's older review template with emoji is not used.

## Layout of the code

| File | What |
|---|---|
| `src/model.rs` | Domain types and Uno's rules: search, filters, notification groups, cookbook check, votes |
| `src/data.rs`, `src/images.rs` | Uno's data and pictures, converted by `tools/convert_uno.py` and `tools/convert_assets.py`, embedded |
| `src/store.rs` | Application state and its operations |
| `src/settings.rs` | Saved settings (theme, notifications switch) |
| `src/theme.rs`, `src/ui.rs`, `src/icons.rs` | Uno's colours, building blocks drawn to Uno Material's sizes, Uno's icons |
| `src/app.rs`, `src/pages/*` | The root with the drawer and the dialog, and one file per Uno page |
| `src/tests.rs` | Scenario tests that drive the mounted app by control name |
| `src/shots.rs` | Screenshot run |

## Tests and screenshots

```bash
cargo test
```

```bash
CHEFS_SHOTS=shots cargo run --release
```

The second walks 25 scenes at a narrow and a wide size in light and dark and writes the PNGs to
`shots/`. `CHEFS_SCENES=home,recipe`, `CHEFS_SIZES=narrow` and `CHEFS_THEMES=dark` narrow it down.
On a machine without a display, prefix it with `xvfb-run -a`.

## Credits and licences

- The design, data, pictures, icons and text are from [Uno Chefs](https://github.com/unoplatform/uno.chefs)
  by the Uno Platform team, Apache License 2.0; its licence text is in `LICENSE-uno-chefs.md`.
- The Apple, Google and carrot icons are Font Awesome Free glyphs (CC BY 4.0), as Uno Chefs uses them.
- Roboto, embedded by FerroUI's Material theme, is under the SIL Open Font License.
- This port's own code is under the Apache License 2.0 (`LICENSE`).
