//! Uno's MapPage ("Near me"): three contributors pinned around Montreal on Bing road tiles,
//! each pin opening a callout with the name and the count of recipes, the user's own location
//! at the pins' centre, Mapsui's zoom buttons, and the tiles' "© Microsoft".
//!
//! Mapsui is a full map engine; FerroUI has none, so this page is one: Web Mercator tiles (see
//! tiles.rs) laid out for the centre and zoom, dragged to pan, zoomed by the wheel and the
//! buttons. It starts where Uno's does, `CenterOnAndZoomTo(centroid, 13)`: 13 metres a pixel.

use crate::images;
use crate::store::use_store;
use crate::tiles;
use crate::ui::{self, button, NavStart};
use ferroui_base::layout::{HorizontalAlignment, VerticalAlignment};
use ferroui_base::media::IImage;
use ferroui_base::media::{Color, Stretch};
use ferroui_base::{Point, Visual};
use ferroui_controls::{Canvas, Grid};
use ferroui_view::prelude::*;
use std::f64::consts::PI;
use std::rc::Rc;

/// Name, latitude, longitude and recipes, as MapPage.xaml.cs has them.
pub const CONTRIBUTORS: [(&str, f64, f64, u32); 3] =
    [("Troyan Smith", 45.5018, -73.5566, 45), ("Niki Samantha", 45.5411, -73.5770, 20), ("Mike Baker", 45.5113, -73.5961, 15)];

const MIN_ZOOM: f64 = 2.0;
const MAX_ZOOM: f64 = 19.0;

/// Web Mercator, from 0 to 1 across the world, west to east and north to south.
fn world(lat: f64, lng: f64) -> (f64, f64) {
    let r = lat.to_radians();
    ((lng + 180.0) / 360.0, (1.0 - (r.tan() + 1.0 / r.cos()).ln() / PI) / 2.0)
}

/// The zoom of a resolution in metres a pixel (Mapsui's resolutions).
fn zoom_of(resolution: f64) -> f64 {
    (2.0 * PI * 6_378_137.0 / 256.0 / resolution).log2()
}

/// The centre of the pins' extent: where Uno puts "My location" and centres the map.
fn start() -> (f64, f64) {
    let points = CONTRIBUTORS.map(|c| world(c.1, c.2));
    let (x0, x1) = points.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.0), b.max(p.0)));
    let (y0, y1) = points.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
    ((x0 + x1) / 2.0, (y0 + y1) / 2.0)
}

/// The pointer's place on the map.
fn local(area: NodeRef<Grid>, get: impl Fn(Option<&Visual>) -> Point) -> Point {
    match area.get_untracked() {
        Some(grid) => {
            let visual: &Visual = &grid;
            get(Some(visual))
        }
        None => get(None),
    }
}

/// Mapsui's ZoomInOutWidget: two 40 square buttons, + over −, pale and see-through.
fn zoom_button(name: &str, glyph: &str, step: f64, zoom: Signal<f64>) -> Element {
    button()
        .name(name.to_string())
        .automation_properties_name(if step > 0.0 { "Zoom in" } else { "Zoom out" })
        .width(40.0)
        .height(40.0)
        .padding(0.0)
        .background(Color::from_argb(150, 0xD3, 0xD3, 0xD3))
        .border_brush(Color::from_argb(150, 0xB0, 0xB0, 0xB0))
        .border_thickness(1.0)
        .corner_radius(2.0)
        .content(rsx! {
            TextBlock { text: glyph.to_string(), font_family: ui::roboto(), font_size: 28.0, foreground: Color::from_argb(170, 0x90, 0x90, 0x90),
                horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center }
        })
        .on_click(move |_| zoom.set((zoom.get_untracked() + step).clamp(MIN_ZOOM, MAX_ZOOM)))
        .into()
}

/// A tile's image at its place; empty while it loads.
fn tile(image: Option<Rc<dyn IImage>>, side: f64, left: f64, top: f64) -> Element {
    image_view(image, side, left, top)
}

fn image_view(source: Option<Rc<dyn IImage>>, side: f64, left: f64, top: f64) -> Element {
    image()
        .source(source)
        .width(side)
        .height(side)
        .stretch(Stretch::Fill)
        .set(Canvas::left_property(), left)
        .set(Canvas::top_property(), top)
        .into()
}

#[component(rerender)]
pub fn MapPage() -> Element {
    let store = use_store();
    let open = use_signal(|| None::<usize>);
    let centre = use_signal(start);
    let zoom = use_signal(|| zoom_of(13.0));
    let size = use_signal(|| (store.width.get_untracked() - if store.wide() { 120.0 } else { 0.0 }, 700.0));
    // Bumped as tiles arrive, to lay them in.
    let arrivals = use_signal(|| 0u32);
    // The drag under way: where the pointer and the centre were when it started.
    let drag = use_signal(|| None::<(Point, (f64, f64))>);
    let area = use_signal(NodeRef::<Grid>::new).get_untracked();
    let _ = arrivals.get();
    let shown = open.get();
    let (cx, cy) = centre.get();
    let z = zoom.get();
    let (w, h) = size.get();

    // The tiles: the level nearest the zoom, scaled to it.
    let level = z.round().clamp(1.0, 19.0) as u8;
    let n = f64::from(1u32 << level);
    let scale = 2f64.powf(z - f64::from(level));
    let (wx, wy) = (cx * n * 256.0, cy * n * 256.0);
    let screen = |x: f64, y: f64| (w / 2.0 + (x - wx) * scale, h / 2.0 + (y - wy) * scale);
    let (tx0, tx1) = (((wx - w / 2.0 / scale) / 256.0).floor() as i64, ((wx + w / 2.0 / scale) / 256.0).floor() as i64);
    let (ty0, ty1) = (((wy - h / 2.0 / scale) / 256.0).floor() as i64, ((wy + h / 2.0 / scale) / 256.0).floor() as i64);
    let mut tiles_shown: Vec<Element> = Vec::new();
    for ty in ty0.max(0)..=ty1.min(n as i64 - 1) {
        for tx in tx0..=tx1 {
            // The world repeats east and west.
            let key = (level, tx.rem_euclid(n as i64) as u32, ty as u32);
            let image = tiles::get(key, move || {
                if arrivals.is_alive() {
                    arrivals.update(|a| *a += 1);
                }
            });
            let (left, top) = screen(tx as f64 * 256.0, ty as f64 * 256.0);
            // A pixel more, so no seam shows between scaled tiles.
            let placed = tile(image, 256.0 * scale + 0.5, left, top);
            tiles_shown.push(ferroui_view::element::with_key(placed, ferroui_view::Key::from(format!("{level}/{tx}/{ty}"))));
        }
    }

    let mut marks: Vec<Element> = Vec::new();
    // The user's location, at the starting centre (Uno has no real location yet either).
    let (sx, sy) = start();
    let (lx, ly) = screen(sx * n * 256.0, sy * n * 256.0);
    // Mapsui's MyLocationLayer symbol, as measured on Uno's map: a 24 dot, a thin blue edge, a
    // white ring and a blue (0, 90, 185) centre.
    let blue = Color::from_rgb(0, 90, 185);
    marks.push(rsx! {
        Border { name: "MyLocation", width: 24.0, height: 24.0, corner_radius: 12.0,
            background: Color::from_rgb(255, 255, 255), border_brush: Color::from_rgb(64, 131, 203), border_thickness: 1.0,
            Canvas.left: lx - 12.0, Canvas.top: ly - 12.0,
            Border { width: 15.0, height: 15.0, corner_radius: 7.5, background: blue,
                horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center }
        }
    });
    for (i, (name, lat, lng, recipes)) in CONTRIBUTORS.iter().enumerate() {
        let (px, py) = world(*lat, *lng);
        let (x, y) = screen(px * n * 256.0, py * n * 256.0);
        let pin = button()
            .name(format!("Pin{i}"))
            .automation_properties_name(name.to_string())
            .padding(0.0)
            // Mapsui draws location_pin.svg at its own 48 square, centred on the point.
            .content(image().source(images::other("location_pin")).width(48.0).height(48.0).stretch(Stretch::Uniform))
            .on_click(move |_| open.set(if open.get_untracked() == Some(i) { None } else { Some(i) }))
            .set(Canvas::left_property(), x - 24.0)
            .set(Canvas::top_property(), y - 24.0);
        marks.push(pin.into());
        if shown == Some(i) {
            marks.push(rsx! {
                Border { name: "Callout", background: Color::from_rgb(255, 255, 255), corner_radius: 8.0, padding: (12.0, 8.0), max_width: 140.0,
                    box_shadow: shadow(0.0, 2.0, 6.0, Color::from_argb(60, 0, 0, 0)),
                    Canvas.left: x - 60.0, Canvas.top: y - 84.0,
                    StackPanel {
                        TextBlock { text: name.to_string(), font_family: ui::roboto(), font_size: 14.0, foreground: Color::from_rgb(0, 0, 0) }
                        TextBlock { text: format!("{recipes} recipes"), font_family: ui::roboto(), font_size: 12.0, foreground: Color::from_argb(97, 28, 27, 31) }
                    }
                }
            });
        }
    }
    let marks = ui::keyed(marks);

    let map = grid()
        .name("MapArea")
        .node_ref(area)
        .background(Color::from_rgb(0xF2, 0xEF, 0xE9))
        .clip_to_bounds(true)
        .on_size_changed(move |e| {
            let s = e.new_size();
            size.set_if_changed((s.width, s.height));
        })
        .on_pointer_pressed(move |e| {
            let p = local(area, |v| e.get_position(v));
            drag.set(Some((p, centre.get_untracked())));
            if let Some(grid) = area.get_untracked() {
                e.pointer().capture(Some(&grid.upcast()));
            }
        })
        .on_pointer_moved(move |e| {
            if let Some((from, (x0, y0))) = drag.get_untracked() {
                let p = local(area, |v| e.get_position(v));
                let world_px = 256.0 * 2f64.powf(zoom.get_untracked());
                centre.set((x0 - (p.x - from.x) / world_px, y0 - (p.y - from.y) / world_px));
            }
        })
        .on_pointer_released(move |e| {
            drag.set(None);
            e.pointer().capture(None);
        })
        .on_pointer_capture_lost(move |_| drag.set(None))
        .on_pointer_wheel_changed(move |e| {
            // A notch is a level, about the pointer, as Mapsui's wheel.
            let p = local(area, |v| e.get_position(v));
            let old = zoom.get_untracked();
            let new = (old + e.delta().y.signum()).clamp(MIN_ZOOM, MAX_ZOOM);
            if new != old {
                let (w, h) = size.get_untracked();
                let (x, y) = centre.get_untracked();
                let (dx, dy) = (p.x - w / 2.0, p.y - h / 2.0);
                let (a, b) = (256.0 * 2f64.powf(old), 256.0 * 2f64.powf(new));
                centre.set((x + dx / a - dx / b, y + dy / a - dy / b));
                zoom.set(new);
            }
            e.set_handled(true);
        })
        .children(vec![rsx! { Canvas { {tiles_shown} } }, rsx! { Canvas { {marks} } }]);
    rsx! {
        Grid { name: "MapPage", row_definitions: [auto(), star(1.0)],
            {ui::nav_bar(store, NavStart::Back("Near me".into()), vec![])}
            Grid { Grid.row: 1,
                {map}
                StackPanel { horizontal_alignment: HorizontalAlignment::Right, vertical_alignment: VerticalAlignment::Bottom, margin: 36.0,
                    {zoom_button("ZoomIn", "+", 1.0, zoom)}
                    {zoom_button("ZoomOut", "−", -1.0, zoom)}
                }
                Border { horizontal_alignment: HorizontalAlignment::Right, vertical_alignment: VerticalAlignment::Bottom, padding: (4.0, 1.0),
                    background: Color::from_argb(180, 255, 255, 255), is_hit_test_visible: false,
                    TextBlock { text: "© Microsoft", font_family: ui::roboto(), font_size: 11.0, foreground: Color::from_rgb(0x33, 0x33, 0x33) }
                }
            }
        }
    }
}
