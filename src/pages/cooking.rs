//! Uno's LiveCookingPage: the video, the steps one page at a time with their ingredients, the
//! pips and Back / Next / Done!, then the completed page with its rating.
//!
//! Uno plays a cooking video here. This build shows the recipe's picture with a play mark on
//! the same black band instead: FerroUI's video player needs GStreamer on Linux.

use crate::icons::{glyph, icon, Icon};
use crate::store::{use_store, Route, Store, Tab};
use crate::ui::{self, NavStart, Type};
use ferroui_base::layout::{HorizontalAlignment, Orientation, VerticalAlignment};
use ferroui_base::media::TextAlignment;
use ferroui_base::CornerRadius;
use ferroui_controls::primitives::ScrollBarVisibility;
use ferroui_view::prelude::*;
use crate::ui::button;

fn video(store: Store, id: u32, wide: bool) -> Element {
    let pal = store.pal();
    let r = store.catalogue.recipe(id);
    let width = if wide { (store.width.get() - 120.0) / 2.0 } else { store.width.get() };
    let height = width * 9.0 / 16.0;
    rsx! {
        Grid { name: "Video", background: pal.brand_black,
            Grid { height, vertical_alignment: if wide { VerticalAlignment::Center } else { VerticalAlignment::Top },
                Border { opacity: 0.6, {ui::recipe_picture(r, CornerRadius::uniform(0.0))} }
                Border { width: 64.0, height: 64.0, corner_radius: 32.0, background: ferroui_base::media::Color::from_argb(150, 0, 0, 0),
                    horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center,
                    {glyph(Icon::Play, 40.0, ferroui_base::media::Color::from_rgb(255, 255, 255))}
                }
            }
        }
    }
}

/// A flow of the step's ingredients, each with a check mark.
fn ingredient_flow(store: Store, items: &[String]) -> Element {
    let pal = store.pal();
    let chips: Vec<Element> = items
        .iter()
        .map(|i| {
            rsx! {
                StackPanel { orientation: Orientation::Horizontal, spacing: 4.0, margin: (8.0, 6.0),
                    {icon(Icon::CheckCircle, pal.on_surface_medium())}
                    {ui::line(i.clone(), Type::BodyMedium, pal.on_surface).vertical_alignment(VerticalAlignment::Center)}
                }
            }
        })
        .collect();
    let chips = ui::keyed(chips);
    rsx! { WrapPanel { horizontal_alignment: HorizontalAlignment::Center, {chips} } }
}

fn rating(store: Store, value: Signal<u8>) -> Element {
    let pal = store.pal();
    let v = value.get();
    let stars: Vec<Element> = (1..=5u8)
        .map(|n| {
            let content = if n <= v { glyph(Icon::Star, 28.0, pal.primary) } else { glyph(Icon::StarOutline, 28.0, pal.on_surface_medium()) };
            ui::icon_button(content, &format!("Star{n}"), move || value.set(n)).width(40.0).into()
        })
        .collect();
    let stars = ui::keyed(stars);
    rsx! { StackPanel { name: "Rating", orientation: Orientation::Horizontal, horizontal_alignment: HorizontalAlignment::Center, {stars} } }
}

#[component(rerender)]
pub fn Cooking(id: u32) -> Element {
    let store = use_store();
    let pal = store.pal();
    let wide = store.wide();
    let page = use_signal(|| 0usize);
    let done = use_signal(|| false);
    let stars = use_signal(|| 0u8);
    let r = store.catalogue.recipe(id);
    let count = r.steps.len();
    let at = page.get().min(count.saturating_sub(1));
    let nav = ui::nav_bar(store, NavStart::Back(r.name.clone()), vec![]);
    if done.get() {
        let fav = store.is_favourite(id);
        let favorite = button()
            .name("Favorite")
            .automation_properties_name("Favorite")
            .content(rsx! {
                StackPanel { orientation: Orientation::Horizontal, spacing: 8.0,
                    {icon(if fav { Icon::HeartFilled } else { Icon::Heart }, pal.on_primary)}
                    {ui::line("Favorite", Type::LabelLarge, pal.on_primary).vertical_alignment(VerticalAlignment::Center)}
                }
            })
            .background(pal.primary)
            .corner_radius(4.0)
            .height(59.0)
            .horizontal_alignment(HorizontalAlignment::Stretch)
            .set(Grid::column_property(), 1)
            .on_click(move |_| {
                batch(|| {
                    store.toggle_favourite(id);
                    store.reset_to(Route::Main);
                    store.tab.set(Tab::Home);
                })
            });
        let body = rsx! {
            Grid { row_definitions: [star(1.0), auto()], margin: if wide { 40.0 } else { 32.0 },
                ScrollViewer { horizontal_scroll_bar_visibility: ScrollBarVisibility::Disabled,
                    StackPanel { spacing: 24.0, vertical_alignment: VerticalAlignment::Center, margin: if wide { 48.0 } else { 0.0 },
                        {ui::illustration(store, "success", 72.0, 72.0)}
                        {ui::centered("Hurray!", Type::TitleLarge, pal.on_surface)}
                        {ui::centered("All steps are completed. Now it’s time to enjoy your meal!", Type::TitleMedium, pal.on_surface)}
                        Border { background: pal.background, corner_radius: 8.0, padding: (16.0, 32.0),
                            StackPanel { spacing: 16.0,
                                {ui::centered("Tell us how was your cooking experience!", Type::BodyMedium, pal.on_surface)}
                                {rating(store, stars)}
                            }
                        }
                    }
                }
                Grid { Grid.row: 1, column_definitions: [star(1.0), star(1.0)], column_spacing: 16.0, margin: if wide { (48.0, 0.0, 48.0, 48.0) } else { (0.0, 0.0, 0.0, 0.0) },
                    {ui::secondary_button(pal, "Previous", move || done.set(false)).horizontal_alignment(HorizontalAlignment::Stretch)}
                    {favorite}
                }
            }
        };
        return if wide {
            rsx! {
                Grid { name: "CookingDone", row_definitions: [auto(), star(1.0)],
                    {nav}
                    Grid { Grid.row: 1, background: pal.surface, column_definitions: [star(1.0), star(1.0)],
                        {ui::recipe_picture(r, CornerRadius::uniform(0.0))}
                        Border { Grid.column: 1, {body} }
                    }
                }
            }
        } else {
            rsx! {
                Grid { name: "CookingDone", row_definitions: [auto(), star(1.0)],
                    {nav}
                    Border { Grid.row: 1, background: pal.surface, {body} }
                }
            }
        };
    }
    let step = &r.steps[at];
    let last = at + 1 >= count;
    let back = if at > 0 {
        ui::secondary_button(pal, "Back", move || page.set(at - 1)).horizontal_alignment(HorizontalAlignment::Stretch).into()
    } else {
        Element::Empty
    };
    let forward = if last {
        ui::primary_button(pal, "Done!", true, move || done.set(true)).name("Next")
    } else {
        ui::primary_button(pal, "Next", true, move || page.set(at + 1))
    }
    .horizontal_alignment(HorizontalAlignment::Stretch)
    .set(Grid::column_property(), if at > 0 { 1 } else { 0 });
    let columns = if at > 0 { vec![star(1.0), star(1.0)] } else { vec![star(1.0)] };
    let steps = rsx! {
        Grid { row_definitions: [star(1.0), auto()], margin: if wide { 40.0 } else { 18.0 },
            ScrollViewer { horizontal_scroll_bar_visibility: ScrollBarVisibility::Disabled, key: at.to_string(),
                StackPanel { spacing: 24.0,
                    {ui::centered(format!("{} - {}", step.number, step.name), Type::TitleLarge, pal.on_surface)}
                    Border { background: pal.background, corner_radius: 8.0, padding: 16.0,
                        StackPanel { spacing: 16.0,
                            {ui::centered("Ingredients:", Type::CaptionLarge, pal.on_surface)}
                            {ingredient_flow(store, &step.ingredients)}
                        }
                    }
                    {ui::text(step.description.clone(), Type::TitleMedium, pal.on_surface).text_alignment(TextAlignment::Center)}
                }
            }
            StackPanel { Grid.row: 1, margin: (40.0, 0.0),
                Border { margin: (0.0, 0.0, 0.0, 16.0), {ui::pips(pal, count, at, None)} }
                Grid { column_definitions: columns, column_spacing: 16.0, height: 59.0,
                    {back}
                    {forward}
                }
            }
        }
    };
    let layout = if wide {
        rsx! {
            Grid { Grid.row: 1, background: pal.surface, column_definitions: [star(1.0), star(1.0)],
                {video(store, id, true)}
                Border { Grid.column: 1, {steps} }
            }
        }
    } else {
        rsx! {
            Grid { Grid.row: 1, background: pal.surface, row_definitions: [auto(), star(1.0)],
                {video(store, id, false)}
                Border { Grid.row: 1, {steps} }
            }
        }
    };
    rsx! {
        Grid { name: "Cooking", row_definitions: [auto(), star(1.0)],
            {nav}
            {layout}
        }
    }
}
