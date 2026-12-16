//! Uno's MapPage ("Near me"): three contributors pinned around Montreal, each pin opening a
//! callout with the name and the count of recipes, and the user's own location.
//!
//! Uno draws Bing road tiles under the pins with Mapsui. This build has no tile provider, so it
//! draws a plain street plan under the same pins, placed by the same coordinates at the same zoom.

use crate::images;
use crate::store::use_store;
use crate::theme::alpha;
use crate::ui::{self, NavStart, Type};
use ferroui_base::layout::{HorizontalAlignment, VerticalAlignment};
use ferroui_base::media::{Color, Stretch};
use ferroui_controls::Canvas;
use ferroui_view::prelude::*;
use crate::ui::button;

/// Name, latitude, longitude and recipes, as MapPage.xaml.cs has them.
pub const CONTRIBUTORS: [(&str, f64, f64, u32); 3] =
    [("Troyan Smith", 45.5018, -73.5566, 45), ("Niki Samantha", 45.5411, -73.5770, 20), ("Mike Baker", 45.5113, -73.5961, 15)];

/// Web Mercator at zoom 13: pixels per degree of longitude, and the y of a latitude.
const SCALE: f64 = 256.0 * 8192.0 / 360.0;
fn mercator_y(lat: f64) -> f64 {
    let r = lat.to_radians();
    (r.tan() + 1.0 / r.cos()).ln().to_degrees() * SCALE
}

#[component(rerender)]
pub fn MapPage() -> Element {
    let store = use_store();
    let pal = store.pal();
    let open = use_signal(|| None::<usize>);
    let shown = open.get();
    let width = store.width.get() - if store.wide() { 120.0 } else { 0.0 };
    // The centre of the pins, as Uno's starting position (the extent's centroid).
    let (min_lng, max_lng) = CONTRIBUTORS.iter().fold((f64::MAX, f64::MIN), |(a, b), c| (a.min(c.2), b.max(c.2)));
    let (min_y, max_y) = CONTRIBUTORS.iter().fold((f64::MAX, f64::MIN), |(a, b), c| (a.min(mercator_y(c.1)), b.max(mercator_y(c.1))));
    let (cx, cy) = ((min_lng + max_lng) / 2.0 * SCALE, (min_y + max_y) / 2.0);
    let height = 700.0;
    let at = |lat: f64, lng: f64| (width / 2.0 + lng * SCALE - cx, height / 2.0 - (mercator_y(lat) - cy));
    let (land, road, water) = if pal.dark {
        (Color::from_rgb(0x2B, 0x2D, 0x31), Color::from_rgb(0x3D, 0x40, 0x45), Color::from_rgb(0x1E, 0x2A, 0x38))
    } else {
        (Color::from_rgb(0xEE, 0xEC, 0xE7), Color::from_rgb(0xFF, 0xFF, 0xFF), Color::from_rgb(0xAA, 0xD3, 0xDF))
    };
    // A street plan: a grid turned like Montreal's, and the river to the south-east.
    let mut streets: Vec<Element> = Vec::new();
    let span = width.max(height) * 1.6;
    for i in -12..=12 {
        let o = i as f64 * 64.0;
        let thick = if i % 4 == 0 { 6.0 } else { 3.0 };
        for (x1, y1, x2, y2) in [(o - span, -span * 0.3 + o, o + span, span * 0.3 + o), (o + span * 0.3, -span, o - span * 0.3, span)] {
            streets.push(
                path()
                    .data(Some(ui::geometry(&format!(
                        "M{},{} L{},{}",
                        width / 2.0 + x1,
                        height / 2.0 + y1,
                        width / 2.0 + x2,
                        height / 2.0 + y2
                    ))))
                    .stroke(road)
                    .stroke_thickness(thick)
                    .into(),
            );
        }
    }
    let river = path()
        .data(Some(ui::geometry(&format!(
            "M{},{} C{},{} {},{} {},{} L{},{} L{},{} Z",
            width / 2.0 + 40.0,
            height,
            width / 2.0 + 140.0,
            height / 2.0 + 80.0,
            width / 2.0 + 260.0,
            height / 2.0 - 40.0,
            width + 400.0,
            height / 2.0 - 120.0,
            width + 400.0,
            height,
            width / 2.0 + 40.0,
            height
        ))))
        .fill(water);
    streets.insert(0, river.into());
    let streets = ui::keyed(streets);
    let mut marks: Vec<Element> = Vec::new();
    // The user's location: Uno puts it at the starting position.
    marks.push(
        image()
            .source(images::other("location_circle"))
            .width(24.0)
            .height(24.0)
            .set(Canvas::left_property(), width / 2.0 - 12.0)
            .set(Canvas::top_property(), height / 2.0 - 12.0)
            .into(),
    );
    for (i, (name, lat, lng, recipes)) in CONTRIBUTORS.iter().enumerate() {
        let (x, y) = at(*lat, *lng);
        let pin = button()
            .name(format!("Pin{i}"))
            .automation_properties_name(name.to_string())
            .content(image().source(images::other("location_pin")).width(32.0).height(40.0).stretch(Stretch::Uniform))
            .on_click(move |_| open.set(if open.get_untracked() == Some(i) { None } else { Some(i) }))
            .set(Canvas::left_property(), x - 16.0)
            .set(Canvas::top_property(), y - 40.0);
        marks.push(pin.into());
        if shown == Some(i) {
            marks.push(rsx! {
                Border { name: "Callout", background: Color::from_rgb(255, 255, 255), corner_radius: 8.0, padding: (12.0, 8.0), max_width: 140.0,
                    box_shadow: shadow(0.0, 2.0, 6.0, Color::from_argb(60, 0, 0, 0)),
                    Canvas.left: x - 60.0, Canvas.top: y - 100.0,
                    StackPanel {
                        TextBlock { text: name.to_string(), font_family: ui::roboto(), font_size: 14.0, foreground: Color::from_rgb(0, 0, 0) }
                        TextBlock { text: format!("{recipes} recipes"), font_family: ui::roboto(), font_size: 12.0, foreground: Color::from_argb(97, 28, 27, 31) }
                    }
                }
            });
        }
    }
    let marks = ui::keyed(marks);
    rsx! {
        Grid { name: "MapPage", row_definitions: [auto(), star(1.0)],
            {ui::nav_bar(store, NavStart::Back("Near me".into()), vec![])}
            Grid { Grid.row: 1, background: land, clip_to_bounds: true,
                Canvas { vertical_alignment: VerticalAlignment::Center, height, {streets} }
                Canvas { vertical_alignment: VerticalAlignment::Center, height, {marks} }
                Border { horizontal_alignment: HorizontalAlignment::Left, vertical_alignment: VerticalAlignment::Bottom, margin: 8.0, padding: (8.0, 4.0),
                    corner_radius: 4.0, background: alpha(pal.surface, 200),
                    {ui::line("Street plan preview: no map tiles in this build", Type::LabelSmall, pal.on_surface_medium())}
                }
            }
        }
    }
}
