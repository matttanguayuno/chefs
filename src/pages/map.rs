//! Cooks near you, on a drawn map, with a list beside or below it.

use crate::fonts;
use crate::icons::{icon_filled, Icon};
use crate::pages::{scroll, top_bar};
use crate::store::{use_store, Sheet};
use crate::theme::mix;
use crate::ui;
use ferroui_base::layout::{HorizontalAlignment, VerticalAlignment};
use ferroui_base::media::{FontWeight, PenLineCap, Stretch};
use ferroui_view::prelude::*;

#[component(rerender)]
pub fn MapPage() -> Element {
    let store = use_store();
    let pal = store.pal();
    let narrow = store.narrow();
    let selected = use_signal(|| None::<u32>);
    let sel = selected.get();
    let near = store.catalogue.nearby_cooks();
    let (w, h) = (600.0, 400.0);
    let land = if pal.dark { rgb(0x1B2723) } else { rgb(0xE7EEE6) };
    let road = if pal.dark { rgb(0x2E3D37) } else { rgb(0xFFFFFF) };
    let park = if pal.dark { rgb(0x1E3A2E) } else { rgb(0xCFE5C8) };
    let water = if pal.dark { rgb(0x1B3140) } else { rgb(0xBFDDEB) };
    let pins: Vec<Element> = near
        .iter()
        .map(|id| {
            let u = store.catalogue.user(*id);
            let p = u.place.unwrap();
            let on = sel == Some(*id);
            let id = *id;
            let color = if on { pal.beet } else { pal.primary };
            rsx! {
                Button { name: format!("Pin{id}"), Canvas.left: p.x * w - 18.0, Canvas.top: p.y * h - 36.0, width: 36.0, height: 36.0,
                    content: icon_filled(Icon::Pin, 34.0, rgb(0xFFFFFF), Some(color)), automation_properties_name: u.name.clone(),
                    on_click: move |_| selected.set(Some(id)) }
            }
        })
        .collect();
    let pins = crate::ui::keyed(pins);
    let map = rsx! {
        Border { name: "Map", corner_radius: 22.0, clip_to_bounds: true, background: land, min_height: 260.0,
            {crate::icons::viewbox_of(rsx! {
                Canvas { width: w, height: h,
                    Ellipse { width: 220.0, height: 140.0, fill: park, Canvas.left: 330.0, Canvas.top: 220.0 }
                    Rectangle { width: 120.0, height: 90.0, radius_x: 18.0, radius_y: 18.0, fill: park, Canvas.left: 60.0, Canvas.top: 40.0 }
                    Path { data: path!("M-20 300 C120 260 200 340 320 300 C430 262 520 330 640 290"), stroke: water, stroke_thickness: 34.0, stroke_line_cap: PenLineCap::Round }
                    Path { data: path!("M0 120 H600 M0 230 H600 M150 0 V400 M300 0 V400 M450 0 V400 M0 40 L600 380"), stroke: road, stroke_thickness: 10.0 }
                    Path { data: path!("M0 340 H600 M80 0 V400 M520 0 V400"), stroke: road, stroke_thickness: 5.0 }
                    // You are here.
                    Ellipse { width: 44.0, height: 44.0, fill: mix(pal.accent, land, 0.6), Canvas.left: 278.0, Canvas.top: 188.0 }
                    Ellipse { width: 18.0, height: 18.0, fill: pal.accent, stroke: rgb(0xFFFFFF), stroke_thickness: 3.0, Canvas.left: 291.0, Canvas.top: 201.0 }
                    {pins}
                }
            }).stretch(Stretch::UniformToFill)}
        }
    };
    let rows: Vec<Element> = near
        .iter()
        .map(|id| {
            let u = store.catalogue.user(*id);
            let id = *id;
            let on = sel == Some(id);
            let content = rsx! {
                Grid { column_definitions: [auto(), star(1.0), auto()],
                    {ui::avatar(&u.name, 44.0)}
                    StackPanel { Grid.column: 1, margin: (12.0, 0.0), vertical_alignment: VerticalAlignment::Center,
                        {ui::label(u.name.clone(), 15.0, pal.text, FontWeight::Bold)}
                        {ui::label(format!("{} recipes · {}", store.catalogue.by_author(id).len(), u.bio), 13.0, pal.muted, FontWeight::Normal)}
                    }
                    TextBlock { Grid.column: 2, text: format!("{:.1} km", u.place.unwrap().km), font_family: fonts::heading(), font_weight: FontWeight::Bold,
                        foreground: pal.primary, vertical_alignment: VerticalAlignment::Center }
                }
            };
            button()
                .name(format!("Near{id}"))
                .content(content)
                .horizontal_content_alignment(HorizontalAlignment::Stretch)
                .padding(10.0)
                .corner_radius(14.0)
                .background(if on { pal.primary_soft } else { ferroui_base::media::Color::from_argb(0, 0, 0, 0) })
                .automation_properties_name(u.name.clone())
                .on_click(move |_| {
                    selected.set(Some(id));
                    store.open(Sheet::Profile(id));
                })
                .into()
        })
        .collect();
    let rows = crate::ui::keyed(rows);
    let list = rsx! { StackPanel { name: "NearList", spacing: 4.0, {rows} } };
    let pad = if narrow { 16.0 } else { 28.0 };
    let content = if narrow {
        rsx! { StackPanel { spacing: 14.0, Border { height: 280.0, {map} } {list} } }
    } else {
        rsx! { Grid { column_definitions: [star(1.6), star(1.0)],
            Border { margin: (0.0, 0.0, 14.0, 0.0), {map} }
            Border { Grid.column: 1, {scroll(list)} } } }
    };
    rsx! {
        Grid { row_definitions: [auto(), star(1.0)],
            {top_bar(store, "Cooks near you", vec![])}
            Border { Grid.row: 1, margin: (pad, 8.0, pad, pad), {if narrow { scroll(content) } else { content }} }
        }
    }
}
