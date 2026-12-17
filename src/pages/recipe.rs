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

/// Uno's ChartControl, with FerroUI's LiveCharts2: a doughnut of three equal PieSeries (fat,
/// protein, carbs, inner radius 60) over the calories, then a RowSeries per nutrient over a
/// track series of 1000, on hidden axes running to 1000. LiveCharts 0.6.0 has no data label
/// formatter, so the "Protein 30/110g" labels are text laid over the chart at each bar's end.
fn nutrition(pal: Palette, r: &Recipe, wide: bool, width: f64) -> Element {
    use ferroui_controls_livecharts::{Axis, CartesianChart, LegendPosition, PieChart, PieSeries, RowSeries, TooltipPosition};
    let n = NUTRITION;
    let (fat, protein, carbs, track_color) = (pal.fat, pal.protein, pal.carbs, pal.track);
    let doughnut = border().height(140.0).with(move |host| {
        let pie = PieChart::new();
        pie.set_legend_position(LegendPosition::Hidden);
        pie.set_tooltip_position(TooltipPosition::Hidden);
        pie.set_animations_speed(0.0);
        for color in [fat, protein, carbs] {
            let s = PieSeries::new();
            s.set_numeric_values([5.0]);
            s.set_fill(Some(color));
            // Uno's InnerRadius is 60, but its ring, as drawn, runs from a radius of 50 to 60 in
            // the 140 high chart: the outer edge is the half height less the hover push-out.
            s.set_inner_radius(50.0);
            s.set_hover_push_out(10.0);
            pie.series().add(s.upcast());
        }
        host.set_child(Some(pie.upcast()));
    });
    // Uno's NutritionChartItem: the share of the daily amount, times 1000; bottom row first.
    let rows = [(fat, n.fat, n.fat_base), (carbs, n.carbs, n.carbs_base), (protein, n.protein, n.protein_base)];
    let plot = (width - if wide { 128.0 } else { 64.0 }).max(80.0);
    let bars_chart = border().height(120.0).with(move |host| {
        let chart = CartesianChart::new();
        // The whole box is the plot, as in Uno: no room kept for the hidden axes.
        chart.set_draw_margin(Some(ferroui_base::Rect::new(0.0, 0.0, plot, 120.0)));
        chart.set_legend_position(LegendPosition::Hidden);
        chart.set_tooltip_position(TooltipPosition::Hidden);
        let x = Axis::new();
        x.set_visible(false);
        x.set_min_limit(Some(0.0));
        x.set_max_limit(Some(1000.0));
        chart.x_axes().add(x);
        let y = Axis::new();
        y.set_visible(false);
        // A band of 40 a row, as Uno's chart lays its three rows out in 120.
        y.set_min_limit(Some(-0.5));
        y.set_max_limit(Some(2.5));
        chart.y_axes().add(y);
        let track = RowSeries::new();
        track.set_numeric_values([1000.0; 3]);
        track.set_fill(Some(track_color));
        track.set_stroke(None);
        track.set_ignores_bar_position(true);
        track.set_max_bar_width(22.0);
        track.set_corner_radius(4.0);
        track.set_padding(1.0);
        chart.series().add(track.upcast());
        // One series a nutrient, so each bar has its own colour (Uno colours each point).
        for (i, (color, value, base)) in rows.into_iter().enumerate() {
            let s = RowSeries::new();
            let mut values = [0.0; 3];
            values[i] = value / base * 1000.0;
            s.set_numeric_values(values);
            s.set_fill(Some(color));
            s.set_stroke(None);
            s.set_ignores_bar_position(true);
            s.set_max_bar_width(22.0);
            s.set_corner_radius(4.0);
            s.set_padding(1.0);
            chart.series().add(s.upcast());
        }
        host.set_child(Some(chart.upcast()));
    });
    let labels: Vec<Element> = rows
        .iter()
        .rev()
        .map(|&(_, value, base)| {
            let name = if base == n.fat_base { "Fat" } else if base == n.carbs_base { "Carbs" } else { "Protein" };
            rsx! {
                TextBlock { text: format!("{name} {value}/{base}g"), font_family: ui::roboto(), font_size: 13.0, foreground: pal.on_surface,
                    vertical_alignment: VerticalAlignment::Center, margin: (plot * value / base + 4.0, 0.0, 0.0, 0.0) }
            }
        })
        .collect();
    let labels = ui::keyed(labels);
    rsx! {
        Border { margin: if wide { 40.0 } else { 16.0 }, padding: if wide { 24.0 } else { 16.0 }, background: pal.surface, corner_radius: 24.0,
            StackPanel { spacing: if wide { 24.0 } else { 5.0 },
                {ui::text("Intake per serving", Type::TitleLarge, pal.on_background).text_alignment(TextAlignment::Center).horizontal_alignment(HorizontalAlignment::Center)}
                Grid { row_definitions: [px(140.0), px(120.0)], row_spacing: if wide { 24.0 } else { 5.0 },
                    {doughnut}
                    StackPanel { horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center,
                        TextBlock { text: r.calories_amount(), font_family: ui::roboto(), font_size: 22.0, foreground: pal.on_surface, horizontal_alignment: HorizontalAlignment::Center }
                        TextBlock { text: "Calories", font_family: ui::roboto(), font_size: 14.0, foreground: pal.on_surface, horizontal_alignment: HorizontalAlignment::Center }
                    }
                    Grid { Grid.row: 1,
                        {bars_chart}
                        UniformGrid { rows: 3, is_hit_test_visible: false, {labels} }
                    }
                }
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
