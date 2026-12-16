//! Home: trending, categories with counts, recently added, popular cooks and cooks near you.

use crate::fonts;
use crate::icons::{icon, Icon};
use crate::model::{Group, SearchFilter};
use crate::pages::{hscroll, main::header_actions, scroll};
use crate::store::{use_store, Route, Sheet, Store, Tab};
use crate::theme::{alpha, hex, mix};
use crate::ui;
use chrono::Timelike;
use ferroui_base::layout::{HorizontalAlignment, Orientation, VerticalAlignment};
use ferroui_base::media::FontWeight;
use ferroui_view::prelude::*;
use std::rc::Rc;

fn greeting(store: Store) -> &'static str {
    match store.now.hour() {
        5..=11 => "Good morning",
        12..=17 => "Good afternoon",
        _ => "Good evening",
    }
}

fn view_all(store: Store, group: Group) -> Option<(&'static str, Rc<dyn Fn()>)> {
    Some(("View all", Rc::new(move || store.search_with(SearchFilter { group: Some(group), ..Default::default() }))))
}

fn search_launcher(store: Store) -> Element {
    let pal = store.pal();
    let content = rsx! {
        Grid { column_definitions: [auto(), star(1.0), auto()],
            {icon(Icon::Search, 20.0, pal.muted)}
            Border { Grid.column: 1, margin: (10.0, 0.0), {ui::label("Search recipes or categories", 15.0, pal.muted, ferroui_base::media::FontWeight::Normal)} }
            Border { Grid.column: 2, {icon(Icon::Filter, 20.0, pal.primary)} }
        }
    };
    button()
        .name("SearchLauncher")
        .content(content)
        .background(pal.surface)
        .border_brush(pal.border)
        .border_thickness(1.0)
        .corner_radius(24.0)
        .padding((16.0, 12.0))
        .horizontal_content_alignment(HorizontalAlignment::Stretch)
        .automation_properties_name("Search")
        .on_click(move |_| store.show_tab(Tab::Search))
        .into()
}

fn category_tile(store: Store, id: u32, name: &str, count: usize) -> Element {
    let pal = store.pal();
    let color = hex(&store.catalogue.category(id).color);
    let tint = if pal.dark { mix(color, pal.surface, 0.7) } else { mix(color, rgb(0xFFFFFF), 0.82) };
    let name = name.to_string();
    let content = rsx! {
        StackPanel { spacing: 8.0,
            Border { width: 40.0, height: 40.0, corner_radius: 12.0, background: color, horizontal_alignment: HorizontalAlignment::Left,
                TextBlock { text: name.chars().next().unwrap_or(' ').to_string(), font_family: fonts::heading(), font_weight: FontWeight::ExtraBold,
                    font_size: 20.0, foreground: rgb(0xFFFFFF), horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center }
            }
            {ui::label(name.clone(), 15.0, pal.text, FontWeight::Bold)}
            {ui::label(format!("{count} recipes"), 13.0, pal.muted, FontWeight::Normal)}
        }
    };
    button()
        .name(format!("Category{id}"))
        .content(content)
        .background(tint)
        .corner_radius(18.0)
        .padding(14.0)
        .width(150.0)
        .horizontal_content_alignment(HorizontalAlignment::Left)
        .automation_properties_name(format!("{name}, {count} recipes"))
        .on_click(move |_| store.search_with(SearchFilter { category: Some(id), ..Default::default() }))
        .into()
}

fn cook(store: Store, id: u32) -> Element {
    let pal = store.pal();
    let user = store.catalogue.user(id);
    let name = user.name.clone();
    let first = name.split_whitespace().next().unwrap_or("").to_string();
    let content = rsx! {
        StackPanel { spacing: 8.0, width: 84.0,
            Border { horizontal_alignment: HorizontalAlignment::Center, {ui::avatar(&name, 64.0)} }
            TextBlock { text: first, font_family: fonts::body(), font_weight: FontWeight::SemiBold, font_size: 14.0, foreground: pal.text,
                horizontal_alignment: HorizontalAlignment::Center }
            TextBlock { text: format!("{:.1}k followers", user.followers as f64 / 1000.0), font_family: fonts::body(), font_size: 12.0,
                foreground: pal.muted, horizontal_alignment: HorizontalAlignment::Center }
        }
    };
    button()
        .name(format!("Cook{id}"))
        .content(content)
        .padding(6.0)
        .corner_radius(14.0)
        .automation_properties_name(name)
        .on_click(move |_| store.open(Sheet::Profile(id)))
        .into()
}

fn near_me(store: Store) -> Element {
    let pal = store.pal();
    let near = store.catalogue.nearby_cooks();
    let closest = store.catalogue.user(near[0]);
    let text = format!("{} cooks share recipes within 5 km. {} is {:.1} km away.", near.len(), closest.name, closest.place.unwrap().km);
    let content = rsx! {
        Grid { column_definitions: [auto(), star(1.0), auto()],
            Border { width: 52.0, height: 52.0, corner_radius: 26.0, background: alpha(pal.on_primary, 40),
                Border { horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center, {icon(Icon::Map, 26.0, pal.on_primary)} }
            }
            StackPanel { Grid.column: 1, margin: (14.0, 0.0), spacing: 4.0, vertical_alignment: VerticalAlignment::Center,
                {ui::heading("Cooks near you", 18.0, pal.on_primary)}
                {ui::body(text, 14.0, alpha(pal.on_primary, 215))}
            }
            Border { Grid.column: 2, vertical_alignment: VerticalAlignment::Center, {icon(Icon::Forward, 22.0, pal.on_primary)} }
        }
    };
    button()
        .name("NearMe")
        .content(content)
        .background(pal.primary)
        .corner_radius(20.0)
        .padding(18.0)
        .horizontal_content_alignment(HorizontalAlignment::Stretch)
        .automation_properties_name("Cooks near you")
        .on_click(move |_| store.go(Route::Map))
        .into()
}

#[component(rerender)]
pub fn Home() -> Element {
    let store = use_store();
    let pal = store.pal();
    let c = store.catalogue;
    let name = store.me.with(|m| m.name.split_whitespace().next().unwrap_or("").to_string());
    let narrow = store.narrow();
    let card_w = if narrow { 250.0 } else { 280.0 };
    let trending: Vec<Element> = c.trending().into_iter().map(|id| ui::recipe_card(store, c.recipe(id), Some(card_w), 150.0)).collect();
    let trending = crate::ui::keyed(trending);
    let recent: Vec<Element> = c.recent().into_iter().map(|id| ui::recipe_card(store, c.recipe(id), Some(card_w * 0.85), 120.0)).collect();
    let recent = crate::ui::keyed(recent);
    let categories: Vec<Element> = c.categories_with_counts().into_iter().map(|(cat, n)| category_tile(store, cat.id, &cat.name, n)).collect();
    let categories = crate::ui::keyed(categories);
    let cooks: Vec<Element> = c.popular_cooks().into_iter().map(|id| cook(store, id)).collect();
    let cooks = crate::ui::keyed(cooks);
    let pad = if narrow { 16.0 } else { 32.0 };
    let body = rsx! {
        StackPanel { spacing: 14.0, margin: (pad, 8.0, pad, 32.0),
            {search_launcher(store)}
            {ui::section(pal, "Trending now", view_all(store, Group::Trending))}
            {hscroll(rsx! { StackPanel { name: "Trending", orientation: Orientation::Horizontal, spacing: 14.0, margin: (0.0, 0.0, 0.0, 12.0), {trending} } })}
            {ui::section(pal, "Categories", None)}
            {hscroll(rsx! { StackPanel { name: "Categories", orientation: Orientation::Horizontal, spacing: 12.0, margin: (0.0, 0.0, 0.0, 12.0), {categories} } })}
            {ui::section(pal, "Recently added", view_all(store, Group::Recent))}
            {hscroll(rsx! { StackPanel { name: "Recent", orientation: Orientation::Horizontal, spacing: 14.0, margin: (0.0, 0.0, 0.0, 12.0), {recent} } })}
            {ui::section(pal, "Popular cooks", view_all(store, Group::Popular))}
            {hscroll(rsx! { StackPanel { name: "Cooks", orientation: Orientation::Horizontal, spacing: 8.0, {cooks} } })}
            {near_me(store)}
        }
    };
    rsx! {
        Grid { row_definitions: [auto(), star(1.0)],
            Grid { column_definitions: [star(1.0), auto()], margin: (pad, 16.0, pad - 8.0, 4.0),
                StackPanel { spacing: 2.0, vertical_alignment: VerticalAlignment::Center,
                    {ui::label(greeting(store), 14.0, pal.muted, FontWeight::Medium)}
                    TextBlock { name: "Greeting", text: format!("{name}, what's cooking?"), font_family: fonts::heading(), font_weight: FontWeight::ExtraBold,
                        font_size: if narrow { 24.0 } else { 28.0 }, foreground: pal.text, text_trimming: ui::ellipsis() }
                }
                StackPanel { Grid.column: 1, orientation: Orientation::Horizontal, spacing: 4.0, {header_actions(store)} }
            }
            Border { Grid.row: 1, {scroll(body)} }
        }
    }
}
