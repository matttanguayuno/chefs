# Chefs: handoff brief

Goal: a faithful FerroUI (Rust) port of [Uno Chefs](https://github.com/unoplatform/uno.chefs): Uno's
data, pictures, colours, icons, text, layouts and behaviour.

## Status

- Done: every Uno page (see README), 28 tests (model, store, and scenario tests that drive the
  mounted app), a screenshot run of 25 scenes, narrow and wide, light and dark.
- Deviations, all listed in the README: no video, no map tiles, Share does nothing, Material 3 controls.

## How it was made

- `tools/convert_uno.py` reads Uno's `AppData/*.json` into `assets/data/chefs.json` with numeric ids
  (Uno uses GUIDs). `tools/convert_assets.py` turns Uno's PNG and SVG assets into the JPEGs and PNGs
  under `assets/images` (needs ImageMagick and cairosvg). Both expect an Uno Chefs checkout.
- Layout sizes come from Uno's XAML: card widths 328 / 160, pictures 144 high, nav bar 64 on
  SurfaceInverse, rail 120, breakpoint 800, drawer 66% / 33%, grid minimum widths 155 / 240.
- Rules come from Uno's services: Trending = first 10, Popular = first 15, Recent = 7 newest,
  notifications grouped by date, a cookbook needs a name and a recipe, the editor lists favourites.

## Next steps worth considering

- Video: `ferroui-media-video-controls` with GStreamer, to play Uno's `CookingVideo.mp4`.
- Map tiles: a tile provider and a pan/zoom map control.
- Packaging: installers and per-platform icons.
