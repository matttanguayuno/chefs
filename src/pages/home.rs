//! Uno's HomePage: Trending Now, Categories, Recently Added and Popular Contributors, each a
//! horizontal strip.

use crate::icons::Icon;
use crate::images;
use crate::model::{Group, SearchFilter};
use crate::store::{use_store, Route, Sheet, Store};
use crate::ui::{self, NavStart, Type};
use ferroui_base::layout::{HorizontalAlignment, Orientation, VerticalAlignment};
use ferroui_base::media::Stretch;
use ferroui_base::CornerRadius;
use ferroui_controls::primitives::ScrollBarVisibility;
use ferroui_view::prelude::*;

/// The nav bar of the three tabs: the signature, then Profile and the bell.
pub fn tab_nav_bar(store: Store) -> Element {
    let me = store.catalogue.current_user;
    ui::nav_bar(
        store,
        NavStart::Logo,
        vec![
            ui::command(store, Icon::PersonOutline, "Profile", move || store.open(Sheet::Profile(me))),
            ui::command(store, Icon::NotificationBell, "Notifications", move || store.open(Sheet::Notifications)),
        ],
    )
}

/// A section title with a text button on the right.
fn header(store: Store, title: &str, action: &str, on: impl Fn() + 'static) -> Element {
    let pal = store.pal();
    rsx! {
        Grid { column_definitions: [star(1.0), auto()], margin: (16.0, 24.0, 16.0, 8.0),
            {ui::text(title.to_string(), Type::TitleMedium, pal.on_background).vertical_alignment(VerticalAlignment::Center)}
            Border { Grid.column: 1, {ui::text_button(pal, action, None, on)} }
        }
    }
}

/// A horizontal strip that scrolls sideways.
fn strip(items: Vec<Element>, spacing: f64) -> Element {
    let items = ui::keyed(items);
    rsx! {
        ScrollViewer { horizontal_scroll_bar_visibility: ScrollBarVisibility::Auto, vertical_scroll_bar_visibility: ScrollBarVisibility::Disabled,
            StackPanel { orientation: Orientation::Horizontal, spacing, margin: (16.0, 0.0), {items} }
        }
    }
}

fn trending_card(store: Store, id: u32) -> Element {
    let pal = store.pal();
    let r = store.catalogue.recipe(id);
    let body = rsx! {
        StackPanel {
            Border { height: 144.0, {ui::recipe_picture(r, CornerRadius::uniform(0.0))} }
            Grid { column_definitions: [star(1.0), auto()], margin: (16.0, 11.0),
                StackPanel { spacing: 2.0, vertical_alignment: VerticalAlignment::Center,
                    {ui::text(r.name.clone(), Type::TitleSmall, pal.on_surface)}
                    {ui::text(r.time_cal(), Type::CaptionMedium, pal.on_surface_medium())}
                }
                Border { Grid.column: 1, margin: (16.0, 0.0, 0.0, 0.0), vertical_alignment: VerticalAlignment::Center,
                    {ui::heart_button(store, id, pal.on_surface)} }
            }
        }
    };
    let card = ui::card_button(pal, body, &r.name, format!("Trending{id}"), move || store.go(Route::Recipe(id)));
    rsx! { Border { width: 328.0, {card} } }
}

fn category_tile(store: Store, id: u32, name: &str, icon_stem: &str, count: usize) -> Element {
    let pal = store.pal();
    let body = rsx! {
        StackPanel { orientation: Orientation::Horizontal, spacing: 8.0, margin: (8.0, 0.0, 16.0, 0.0),
            Image { source: images::category(icon_stem), width: 60.0, height: 60.0, stretch: Stretch::Uniform }
            StackPanel { vertical_alignment: VerticalAlignment::Center,
                {ui::line(name.to_string(), Type::TitleMedium, pal.on_surface)}
                {ui::line(format!("{count} recipes"), Type::BodyMedium, pal.on_surface_medium())}
            }
        }
    };
    let filter = SearchFilter { category: Some(id), ..Default::default() };
    ui::card_button(pal, body, name, format!("Category{id}"), move || store.search_with(filter.clone()))
}

fn recent_card(store: Store, id: u32) -> Element {
    let pal = store.pal();
    let r = store.catalogue.recipe(id);
    let body = rsx! {
        StackPanel {
            Border { height: 144.0, {ui::recipe_picture(r, CornerRadius::uniform(0.0))} }
            StackPanel { spacing: 4.0, margin: 16.0,
                {ui::line(r.name.clone(), Type::TitleSmall, pal.on_surface)}
                {ui::text(r.calories.clone(), Type::CaptionMedium, pal.on_surface_medium())}
            }
        }
    };
    let card = ui::card_button(pal, body, &r.name, format!("Recent{id}"), move || store.go(Route::Recipe(id)));
    rsx! { Border { width: 160.0, {card} } }
}

fn creator_card(store: Store, id: u32) -> Element {
    let pal = store.pal();
    let wide = store.wide();
    let u = store.catalogue.user(id);
    let align = if wide { HorizontalAlignment::Left } else { HorizontalAlignment::Center };
    let words = rsx! {
        StackPanel { spacing: 4.0, vertical_alignment: VerticalAlignment::Center, margin: if wide { (0.0, 0.0, 10.0, 0.0) } else { (10.0, 0.0, 10.0, 8.0) },
            {ui::text(u.name.clone(), Type::TitleSmall, pal.on_surface).horizontal_alignment(align)
                .text_alignment(if wide { ferroui_base::media::TextAlignment::Left } else { ferroui_base::media::TextAlignment::Center })}
            {ui::text(format!("{} recipes", u.recipes), Type::BodyMedium, pal.on_surface_medium()).horizontal_alignment(align)}
        }
    };
    let body = rsx! {
        StackPanel { orientation: if wide { Orientation::Horizontal } else { Orientation::Vertical }, spacing: 8.0,
            Border { margin: (10.0, 8.0), horizontal_alignment: HorizontalAlignment::Center, {ui::person_picture(&u.image, 96.0)} }
            {words}
        }
    };
    ui::card_button(pal, body, &u.name, format!("Creator{id}"), move || store.open(Sheet::Profile(id)))
}

#[component(rerender)]
pub fn Home() -> Element {
    let store = use_store();
    let cat = store.catalogue;
    // Read so that the hearts follow the favourites.
    let _ = store.favourites.get();
    let trending: Vec<Element> = cat.trending().into_iter().map(|id| trending_card(store, id)).collect();
    let categories: Vec<Element> =
        cat.categories_with_counts().into_iter().map(|(c, n)| category_tile(store, c.id, &c.name, &c.icon, n)).collect();
    let recent: Vec<Element> = cat.recent().into_iter().map(|id| recent_card(store, id)).collect();
    let creators: Vec<Element> = cat.popular_creators().into_iter().map(|id| creator_card(store, id)).collect();
    let pal = store.pal();
    rsx! {
        Grid { name: "HomePage", row_definitions: [auto(), star(1.0)],
            {tab_nav_bar(store)}
            ScrollViewer { Grid.row: 1,
                StackPanel { margin: (0.0, 0.0, 0.0, 16.0),
                    {header(store, "Trending Now", "View all", move || store.search_with(SearchFilter { group: Some(Group::Popular), ..Default::default() }))}
                    {strip(trending, 8.0)}
                    {ui::text("Categories", Type::TitleMedium, pal.on_background).margin((16.0, 32.0, 16.0, 16.0))}
                    {strip(categories, 8.0)}
                    {header(store, "Recently Added", "View all", move || store.search_with(SearchFilter { group: Some(Group::Recent), ..Default::default() }))}
                    {strip(recent, 8.0)}
                    {header(store, "Popular Contributors", "Near me", move || store.go(Route::Map))}
                    {strip(creators, 16.0)}
                }
            }
        }
    }
}
