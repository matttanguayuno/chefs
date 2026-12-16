//! Uno's RecipeDetailsPage: the author, the picture with its facts card, and the Ingredients,
//! Steps, Reviews and Nutrition tabs, with the Start Cooking! button.

use crate::icons::{glyph, icon, Icon};
use crate::model::{vote_counts, Recipe, Vote, NUTRITION};
use crate::store::{use_store, Route, Store};
use crate::theme::Palette;
use crate::ui::{self, NavStart, Type};
use ferroui_base::layout::{HorizontalAlignment, Orientation, VerticalAlignment};
use ferroui_base::media::TextAlignment;
use ferroui_base::CornerRadius;
use ferroui_controls::primitives::ScrollBarVisibility;
use ferroui_view::prelude::*;
use crate::ui::button;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DetailTab {
    Ingredients,
    Steps,
    Reviews,
    Nutrition,
}

/// The three facts: time, level, calories. A row under the picture when narrow; a column on it
/// when wide.
fn facts(pal: Palette, r: &Recipe, wide: bool) -> Element {
    let fact = |i: Icon, t: String| -> Element {
        rsx! {
            StackPanel { spacing: 4.0, vertical_alignment: VerticalAlignment::Center, horizontal_alignment: HorizontalAlignment::Center,
                {icon(i, pal.on_surface)}
                {ui::text(t, Type::BodySmall, pal.on_surface_medium()).text_alignment(TextAlignment::Center).horizontal_alignment(HorizontalAlignment::Center)}
            }
        }
    };
    let items = ui::keyed(vec![
        fact(Icon::Timer, r.cook_time()),
        fact(Icon::StarOutline, r.difficulty.label().to_string()),
        fact(Icon::Fire, r.calories.clone()),
    ]);
    if wide {
        rsx! {
            Border { name: "Facts", background: pal.surface, corner_radius: 4.0, width: 98.0, height: 317.0, margin: (14.0, 14.0, 0.0, 0.0),
                horizontal_alignment: HorizontalAlignment::Left, vertical_alignment: VerticalAlignment::Top,
                UniformGrid { rows: 3, {items} }
            }
        }
    } else {
        rsx! {
            Border { name: "Facts", background: pal.surface, corner_radius: 4.0, width: 358.0, height: 74.0, margin: (16.0, 263.0, 16.0, 0.0),
                horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Top,
                UniformGrid { columns: 3, {items} }
            }
        }
    }
}

fn ingredients(pal: Palette, r: &Recipe, wide: bool) -> Element {
    let rows: Vec<Element> = r
        .ingredients
        .iter()
        .map(|i| {
            rsx! {
                Border { height: 60.0, background: pal.surface, corner_radius: 4.0, padding: (8.0, 0.0, 16.0, 0.0),
                    Grid { column_definitions: [star(1.0), auto()],
                        {ui::text(i.name.clone(), Type::TitleMedium, pal.on_surface).margin(16.0).vertical_alignment(VerticalAlignment::Center)}
                        Border { Grid.column: 1, background: pal.background, padding: 8.0, corner_radius: 4.0, vertical_alignment: VerticalAlignment::Center,
                            {ui::line(i.quantity.clone(), Type::BodySmall, pal.on_secondary_container)}
                        }
                    }
                }
            }
        })
        .collect();
    let rows = ui::keyed(rows);
    rsx! {
        StackPanel { spacing: if wide { 16.0 } else { 8.0 }, margin: if wide { (40.0, 40.0, 40.0, 40.0) } else { (16.0, 24.0, 16.0, 16.0) },
            {ui::text(format!("{} items", r.ingredients.len()), Type::BodyLarge, pal.on_surface)}
            StackPanel { spacing: 2.0, {rows} }
        }
    }
}

fn steps(pal: Palette, r: &Recipe, wide: bool) -> Element {
    let rows: Vec<Element> = r
        .steps
        .iter()
        .map(|s| {
            rsx! {
                Border { background: pal.surface, corner_radius: 4.0,
                    StackPanel { spacing: 8.0, margin: 16.0,
                        {ui::text(s.name.clone(), Type::TitleSmall, pal.on_surface)}
                        {ui::text(s.description.clone(), Type::BodyMedium, pal.on_surface_medium())}
                    }
                }
            }
        })
        .collect();
    let rows = ui::keyed(rows);
    rsx! {
        StackPanel { spacing: if wide { 16.0 } else { 8.0 }, margin: if wide { 40.0 } else { 16.0 },
            {ui::text(format!("{} steps", r.steps.len()), Type::BodyLarge, pal.on_surface)}
            StackPanel { spacing: 2.0, {rows} }
        }
    }
}

fn thumb(store: Store, recipe: u32, index: usize, kind: Vote, count: usize, on: bool) -> Element {
    let pal = store.pal();
    let glyph_icon = match (kind, on) {
        (Vote::Like, false) => Icon::ThumbUpOff,
        (Vote::Like, true) => Icon::ThumbUp,
        (Vote::Dislike, false) => Icon::ThumbDownOff,
        (Vote::Dislike, true) => Icon::ThumbDown,
    };
    let name = match kind {
        Vote::Like => format!("Like{index}"),
        Vote::Dislike => format!("Dislike{index}"),
    };
    let body = rsx! {
        StackPanel { orientation: Orientation::Horizontal, spacing: if store.wide() { 8.0 } else { 5.0 },
            {icon(glyph_icon, pal.primary)}
            {ui::line(count.to_string(), Type::LabelLarge, pal.primary).vertical_alignment(VerticalAlignment::Center)}
        }
    };
    button()
        .name(name.clone())
        .automation_properties_name(name)
        .content(body)
        .corner_radius(20.0)
        .padding((2.0, 8.0))
        .on_click(move |_| store.vote(recipe, index, kind))
        .into()
}

fn reviews(store: Store, r: &Recipe, wide: bool) -> Element {
    let pal = store.pal();
    if r.reviews.is_empty() {
        return rsx! {
            StackPanel { spacing: 24.0, margin: if wide { (40.0, 40.0, 40.0, 40.0) } else { (16.0, 24.0, 16.0, 24.0) },
                {ui::illustration(store, "empty_recipe", 72.0, 72.0)}
                {ui::centered("No Reviews Yet", Type::TitleLarge, pal.on_surface)}
            }
        };
    }
    let me = store.catalogue.current_user;
    let rows: Vec<Element> = r
        .reviews
        .iter()
        .enumerate()
        .map(|(i, rev)| {
            let mine = store.vote_of(r.id, i);
            let (likes, dislikes) = vote_counts(rev, me, mine);
            rsx! {
                Border { background: pal.surface, corner_radius: 4.0, padding: 16.0,
                    Grid { column_definitions: [auto(), star(1.0)], column_spacing: 16.0,
                        Border { vertical_alignment: VerticalAlignment::Top, {ui::person_picture(&rev.image, 60.0)} }
                        StackPanel { Grid.column: 1, spacing: 8.0, vertical_alignment: VerticalAlignment::Center,
                            {ui::text(rev.text.clone(), Type::BodyMedium, pal.on_surface)}
                            {ui::text(rev.name.clone(), Type::BodyMedium, pal.on_surface_medium())}
                            StackPanel { orientation: Orientation::Horizontal, spacing: if wide { 24.0 } else { 8.0 },
                                margin: if wide { (0.0, 16.0, 0.0, 0.0) } else { (0.0, 16.0, 0.0, 16.0) },
                                {thumb(store, r.id, i, Vote::Like, likes, mine == Some(Vote::Like))}
                                // Uno keeps one bool, UserLike, and checks the dislike toggle whenever it is
                                // false: so the thumb-down is drawn filled unless the review is liked.
                                {thumb(store, r.id, i, Vote::Dislike, dislikes, mine != Some(Vote::Like))}
                            }
                        }
                    }
                }
            }
        })
        .collect();
    let rows = ui::keyed(rows);
    rsx! {
        StackPanel { spacing: if wide { 16.0 } else { 8.0 }, margin: if wide { (40.0, 40.0, 40.0, 40.0) } else { (16.0, 24.0, 16.0, 24.0) },
            {ui::text(format!("{} comments", r.reviews.len()), Type::BodyLarge, pal.on_surface)}
            StackPanel { spacing: 2.0, {rows} }
        }
    }
}

/// An arc of the donut from `a0` to `a1` degrees (clockwise from the top), as a filled ring
/// segment centred on (cx, cy).
fn ring_segment(cx: f64, cy: f64, outer: f64, inner: f64, a0: f64, a1: f64) -> String {
    let p = |r: f64, a: f64| {
        let t = (a - 90.0).to_radians();
        (cx + r * t.cos(), cy + r * t.sin())
    };
    let (x0, y0) = p(outer, a0);
    let (x1, y1) = p(outer, a1);
    let (x2, y2) = p(inner, a1);
    let (x3, y3) = p(inner, a0);
    let large = if a1 - a0 > 180.0 { 1 } else { 0 };
    format!(
        "M{x0:.2},{y0:.2} A{outer},{outer} 0 {large} 1 {x1:.2},{y1:.2} L{x2:.2},{y2:.2} A{inner},{inner} 0 {large} 0 {x3:.2},{y3:.2} Z"
    )
}

/// Uno's ChartControl: a donut in three equal parts with the calories inside, then a bar per
/// nutrient against its daily amount.
fn nutrition(pal: Palette, r: &Recipe, wide: bool, width: f64) -> Element {
    let n = NUTRITION;
    // LiveCharts draws the series clockwise from the top: carbs, fat, protein.
    let parts = [(pal.carbs, 0.0, 120.0), (pal.fat, 120.0, 240.0), (pal.protein, 240.0, 360.0)];
    let arcs: Vec<Element> = parts
        .iter()
        .map(|&(color, a0, a1)| path().data(Some(ui::geometry(&ring_segment(75.0, 75.0, 75.0, 66.0, a0, a1)))).fill(color).into())
        .collect();
    let arcs = ui::keyed(arcs);
    let canvas = rsx! { Canvas { width: 150.0, height: 150.0, {arcs} } };
    let donut = viewbox()
        .set(ferroui_controls::Viewbox::child_property(), canvas)
        .stretch(ferroui_base::media::Stretch::Uniform)
        .height(120.0)
        .horizontal_alignment(HorizontalAlignment::Center);
    let bars: Vec<Element> = [
        (pal.protein, format!("Protein {}/{}g", n.protein, n.protein_base), n.protein / n.protein_base),
        (pal.carbs, format!("Carbs {}/{}g", n.carbs, n.carbs_base), n.carbs / n.carbs_base),
        (pal.fat, format!("Fat {}/{}g", n.fat, n.fat_base), n.fat / n.fat_base),
    ]
    .into_iter()
    .map(|(color, label, share)| {
        let track = (width - if wide { 128.0 } else { 64.0 }).max(80.0);
        rsx! {
            Grid { height: 21.0,
                Border { background: pal.track }
                Border { background: color, width: track * share, horizontal_alignment: HorizontalAlignment::Left }
                TextBlock { text: label, font_family: ui::roboto(), font_size: 12.0, foreground: pal.on_surface, vertical_alignment: VerticalAlignment::Center,
                    margin: (track * share + 6.0, 0.0, 0.0, 0.0) }
            }
        }
    })
    .collect();
    let bars = ui::keyed(bars);
    rsx! {
        Border { margin: if wide { 40.0 } else { 16.0 }, padding: if wide { 24.0 } else { 16.0 }, background: pal.surface, corner_radius: 24.0,
            StackPanel { spacing: if wide { 24.0 } else { 5.0 },
                {ui::text("Intake per serving", Type::TitleLarge, pal.on_background).text_alignment(TextAlignment::Center).horizontal_alignment(HorizontalAlignment::Center)}
                Grid { height: 120.0, margin: (0.0, 8.0, 0.0, 0.0),
                    {donut}
                    StackPanel { horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center,
                        TextBlock { text: r.calories_amount(), font_family: ui::roboto(), font_size: 20.0, foreground: pal.on_surface, horizontal_alignment: HorizontalAlignment::Center }
                        TextBlock { text: "Calories", font_family: ui::roboto(), font_size: 12.0, foreground: pal.on_surface, horizontal_alignment: HorizontalAlignment::Center }
                    }
                }
                StackPanel { spacing: 19.0, margin: (0.0, 16.0, 0.0, 8.0), {bars} }
            }
        }
    }
}

#[component(rerender)]
pub fn RecipePage(id: u32) -> Element {
    let store = use_store();
    let pal = store.pal();
    let wide = store.wide();
    let tab = use_signal(|| DetailTab::Ingredients);
    let current = tab.get();
    let r = store.catalogue.recipe(id);
    let author = store.catalogue.user(r.author);
    let fav = store.is_favourite(id);
    let _ = store.votes.get();
    let commands = vec![
        // Uno opens the system's share sheet; a desktop window has none, so Share does nothing.
        ui::command(store, Icon::Share, "Share", || {}),
        ui::icon_button(icon(if fav { Icon::HeartFilled } else { Icon::Heart }, pal.on_surface_inverse), "Favorite", move || store.toggle_favourite(id)).into(),
    ];
    let content_width = if wide { (store.width.get() - 120.0) / 2.0 } else { store.width.get() };
    let body = match current {
        DetailTab::Ingredients => ingredients(pal, r, wide),
        DetailTab::Steps => steps(pal, r, wide),
        DetailTab::Reviews => reviews(store, r, wide),
        DetailTab::Nutrition => nutrition(pal, r, wide, content_width),
    };
    let body = rsx! { Border { key: format!("{current:?}"), {body} } };
    let tabs = ui::top_tabs(
        pal,
        &[
            (DetailTab::Ingredients, "Ingredients"),
            (DetailTab::Steps, "Steps"),
            (DetailTab::Reviews, "Reviews"),
            (DetailTab::Nutrition, "Nutrition"),
        ],
        current,
        move |t| tab.set(t),
    );
    let by = rsx! {
        StackPanel { orientation: Orientation::Horizontal, spacing: 8.0, margin: 16.0,
            {ui::person_picture(&author.image, 32.0)}
            {ui::text(format!("By {}", author.name), Type::BodySmall, pal.on_background_medium()).vertical_alignment(VerticalAlignment::Center)}
        }
    };
    let fab = ui::fab(pal, "Start Cooking!", "StartCooking", glyph(Icon::Carrot, 18.0, pal.on_primary), move || store.go(Route::Cooking(id)));
    let page = if wide {
        rsx! {
            Grid { row_definitions: [auto(), star(1.0)],
                {by}
                Grid { Grid.row: 1, column_definitions: [star(1.0), star(1.0)],
                    Grid {
                        {ui::recipe_picture(r, CornerRadius::uniform(0.0))}
                        {facts(pal, r, true)}
                    }
                    Grid { Grid.column: 1, row_definitions: [auto(), star(1.0)], background: pal.background,
                        Border { margin: (40.0, 0.0), {tabs} }
                        ScrollViewer { Grid.row: 1, horizontal_scroll_bar_visibility: ScrollBarVisibility::Disabled,
                            Border { padding: (0.0, 0.0, 0.0, 92.0), {body} }
                        }
                    }
                }
            }
        }
    } else {
        rsx! {
            ScrollViewer { horizontal_scroll_bar_visibility: ScrollBarVisibility::Disabled,
                StackPanel { margin: (0.0, 0.0, 0.0, 92.0),
                    {by}
                    Grid { margin: (0.0, 0.0, 0.0, 8.0),
                        Border { height: 300.0, vertical_alignment: VerticalAlignment::Top, {ui::recipe_picture(r, CornerRadius::uniform(0.0))} }
                        {facts(pal, r, false)}
                    }
                    Border { margin: (0.0, 16.0, 0.0, 0.0), {tabs} }
                    {body}
                }
            }
        }
    };
    rsx! {
        Grid { name: "RecipePage", row_definitions: [auto(), star(1.0)],
            {ui::nav_bar(store, NavStart::Back(r.name.clone()), commands)}
            Grid { Grid.row: 1,
                {page}
                {fab}
            }
        }
    }
}
