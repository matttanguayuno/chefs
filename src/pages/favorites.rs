//! Uno's FavoriteRecipesPage (All Recipes and My Cookbooks), CookbookDetailPage and
//! CreateUpdateCookbookPage.

use crate::icons::{icon, Icon};
use crate::model::{Cookbook, Group, SearchFilter};
use crate::pages::home::tab_nav_bar;
use crate::store::{use_store, Route, Store};
use crate::ui::{self, NavStart, Type};
use ferroui_base::layout::{HorizontalAlignment, VerticalAlignment};
use ferroui_base::CornerRadius;
use ferroui_controls::primitives::ScrollBarVisibility;
use ferroui_view::prelude::*;
use crate::ui::button;

pub const NO_FAVORITES: &str = "You haven't added any recipes to your favorites. Start exploring and find delicious recipes to try and love! Once you've found a recipe you enjoy, click on the heart icon to add it to your favorites for easy access later.";
pub const NO_COOKBOOKS: &str = "It looks like you haven't created any cookbooks yet. Cookbooks are a great way to organize your recipes into collections. ";

/// The grid of the favourites and the cookbooks: 2 columns of 155 at least when narrow, up to 7
/// of 240 when wide.
fn favorites_grid(store: Store, items: Vec<Element>, available: f64) -> Element {
    if store.wide() {
        ui::grid(items, available, 240.0, 7, 15.0)
    } else {
        ui::grid(items, available, 155.0, 2, 8.0)
    }
}

/// The page's content width: the window less the rail and the padding.
fn available(store: Store, padding: f64) -> f64 {
    store.width.get() - if store.wide() { 120.0 } else { 0.0 } - 2.0 * padding
}

fn cookbook_card(store: Store, cb: &Cookbook) -> Element {
    let pal = store.pal();
    let id = cb.id;
    let pic = |i: usize| cb.recipes.get(i).map(|r| ui::recipe_picture(store.catalogue.recipe(*r), CornerRadius::uniform(12.0)));
    let first: Element = pic(0).map(Into::into).unwrap_or(Element::Empty);
    let second: Element = pic(1).map(Into::into).unwrap_or(Element::Empty);
    let third: Element = match pic(2) {
        Some(p) => p.into(),
        None => button()
            .name(format!("AddTo{id}"))
            .automation_properties_name("Add recipes")
            .content(icon(Icon::Add, pal.on_surface))
            .background(pal.background)
            .corner_radius(12.0)
            .min_height(57.0)
            .horizontal_alignment(HorizontalAlignment::Stretch)
            .vertical_alignment(VerticalAlignment::Stretch)
            .on_click(move |_| store.go(Route::CookbookEditor(Some(id))))
            .into(),
    };
    let body = rsx! {
        StackPanel { margin: 4.0,
            Grid { height: 144.0, column_definitions: [star(1.0), star(1.0)], column_spacing: 4.0,
                Border { corner_radius: 12.0, {first} }
                Grid { Grid.column: 1, row_definitions: [star(1.0), star(1.0)], row_spacing: 4.0,
                    Border { background: pal.background, corner_radius: 12.0, {second} }
                    Border { Grid.row: 1, corner_radius: 12.0, {third} }
                }
            }
            StackPanel { margin: 12.0, spacing: 2.0,
                {ui::line(cb.name.clone(), Type::TitleSmall, pal.on_surface)}
                {ui::text(if cb.recipes.len() == 1 { "1 recipe".to_string() } else { format!("{} recipes", cb.recipes.len()) }, Type::CaptionMedium, pal.on_surface_medium())}
            }
        }
    };
    ui::card_button(pal, body, &cb.name, format!("Cookbook{id}"), move || store.go(Route::Cookbook(id)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FavTab {
    Recipes,
    Cookbooks,
}

#[component(rerender)]
pub fn FavoritesPage() -> Element {
    let store = use_store();
    let pal = store.pal();
    let tab = use_signal(|| FavTab::Recipes);
    let current = tab.get();
    let favourites = store.favourites.get();
    let cookbooks = store.cookbooks.get();
    let width = available(store, 16.0);
    let body = match current {
        FavTab::Recipes if favourites.is_empty() => ui::empty_state(
            store,
            "empty_box",
            (72.0, 72.0),
            "No Favorites Yet",
            NO_FAVORITES,
            Some(
                ui::text_button(pal, "See popular recipes", Some(Icon::StarOutline), move || {
                    store.search_with(SearchFilter { group: Some(Group::Popular), ..Default::default() })
                })
                .into(),
            ),
        ),
        FavTab::Recipes => {
            let cards = favourites.iter().map(|&id| ui::recipe_card(store, store.catalogue.recipe(id))).collect();
            rsx! {
                ScrollViewer { vertical_scroll_bar_visibility: ScrollBarVisibility::Hidden,
                    StackPanel {
                        {ui::text(format!("{} results", favourites.len()), Type::BodyLarge, pal.on_background).margin((0.0, 0.0, 0.0, 10.0))}
                        {favorites_grid(store, cards, width)}
                    }
                }
            }
        }
        FavTab::Cookbooks => {
            let list = if cookbooks.is_empty() {
                ui::empty_state(
                    store,
                    "empty_box",
                    (72.0, 72.0),
                    "No Cookbooks Created",
                    NO_COOKBOOKS,
                    Some(ui::text_button(pal, "Create cookbook", Some(Icon::Add), move || store.go(Route::CookbookEditor(None))).into()),
                )
            } else {
                let cards = cookbooks.iter().map(|cb| cookbook_card(store, cb)).collect();
                rsx! {
                    ScrollViewer { vertical_scroll_bar_visibility: ScrollBarVisibility::Hidden,
                        Border { margin: (0.0, 0.0, 0.0, 16.0), {favorites_grid(store, cards, width)} }
                    }
                }
            };
            rsx! {
                Grid {
                    {list}
                    Border { margin: (0.0, 0.0, 8.0, 8.0), {ui::fab(pal, "Add", "AddCookbook", icon(Icon::Add, pal.on_primary), move || store.go(Route::CookbookEditor(None)))} }
                }
            }
        }
    };
    let tabs = ui::top_tabs(pal, &[(FavTab::Recipes, "All Recipes"), (FavTab::Cookbooks, "My Cookbooks")], current, move |t| tab.set(t));
    rsx! {
        Grid { name: "FavoritesPage", row_definitions: [auto(), star(1.0)],
            {tab_nav_bar(store)}
            Grid { Grid.row: 1, margin: 16.0, row_definitions: [auto(), star(1.0)], row_spacing: 16.0,
                {tabs}
                Border { Grid.row: 1, key: format!("{current:?}"), {body} }
            }
        }
    }
}

#[component(rerender)]
pub fn CookbookPage(id: u32) -> Element {
    let store = use_store();
    let pal = store.pal();
    let _ = store.favourites.get();
    let Some(cb) = store.cookbook(id) else { return Element::Empty };
    let width = available(store, 16.0);
    let cards = cb.recipes.iter().map(|&r| ui::recipe_card(store, store.catalogue.recipe(r))).collect();
    rsx! {
        Grid { name: "CookbookPage", row_definitions: [auto(), star(1.0)],
            {ui::nav_bar(store, NavStart::Back(cb.name.clone()), vec![])}
            Grid { Grid.row: 1,
                ScrollViewer { vertical_scroll_bar_visibility: ScrollBarVisibility::Hidden,
                    StackPanel { margin: 16.0,
                        {ui::text(format!("{} results", cb.recipes.len()), Type::BodyLarge, pal.on_background).margin((0.0, 0.0, 0.0, 16.0))}
                        {favorites_grid(store, cards, width)}
                    }
                }
                {ui::fab(pal, "Edit", "EditCookbook", icon(Icon::Edit, pal.on_primary), move || store.go(Route::CookbookEditor(Some(id))))}
            }
        }
    }
}

/// A favourite in the editor: a filled heart when it is in the cookbook.
fn pick_card(store: Store, id: u32, selected: bool, on: impl Fn() + 'static) -> Element {
    let pal = store.pal();
    let r = store.catalogue.recipe(id);
    let body = rsx! {
        StackPanel {
            Border { height: 144.0, {ui::recipe_picture(r, CornerRadius::uniform(0.0))} }
            Grid { column_definitions: [star(1.0), auto()], column_spacing: 16.0, margin: 16.0,
                StackPanel { spacing: 4.0, vertical_alignment: VerticalAlignment::Center,
                    {ui::line(r.name.clone(), Type::TitleSmall, pal.on_surface)}
                    {ui::line(r.time_cal(), Type::CaptionMedium, pal.on_surface_medium())}
                }
                Border { Grid.column: 1, vertical_alignment: VerticalAlignment::Top,
                    {if selected { icon(Icon::HeartFilled, pal.primary) } else { icon(Icon::Heart, pal.on_surface) }}
                }
            }
        }
    };
    ui::card_button(pal, body, &r.name, format!("Pick{id}"), on)
}

#[component(rerender)]
pub fn CookbookEditor(id: Option<u32>) -> Element {
    let store = use_store();
    let pal = store.pal();
    let existing = id.and_then(|i| store.cookbook(i));
    let name = use_signal(|| existing.as_ref().map(|c| c.name.clone()).unwrap_or_default());
    let picked = use_signal(|| existing.as_ref().map(|c| c.recipes.clone()).unwrap_or_default());
    let chosen = picked.get();
    let width = available(store, 16.0);
    let cards: Vec<Element> = store
        .favourites
        .get()
        .into_iter()
        .map(|r| {
            let on = chosen.contains(&r);
            pick_card(store, r, on, move || {
                picked.update(|p| {
                    if let Some(i) = p.iter().position(|x| *x == r) {
                        p.remove(i);
                    } else {
                        p.push(r);
                    }
                })
            })
        })
        .collect();
    let (title, subtitle, save) =
        if id.is_some() { ("Update Cookbook", "Manage cookbook's recipes", "Apply change") } else { ("Create Cookbook", "Add recipes", "Create cookbook") };
    let cancel = ui::primary_button(pal, "Cancel", true, move || store.back()).horizontal_alignment(HorizontalAlignment::Stretch);
    let submit = ui::primary_button(pal, save, true, move || {
        store.save_cookbook(id, &name.get_untracked(), picked.get_untracked());
    })
    .horizontal_alignment(HorizontalAlignment::Stretch)
    .set(Grid::column_property(), 1);
    rsx! {
        Grid { name: "CookbookEditor", row_definitions: [auto(), star(1.0), px(108.0)],
            {ui::nav_bar(store, NavStart::Back(title.into()), vec![])}
            ScrollViewer { Grid.row: 1, horizontal_scroll_bar_visibility: ScrollBarVisibility::Disabled,
                StackPanel { margin: 16.0, spacing: 16.0,
                    {ui::text_field(pal, name, "Cookbook name", None)}
                    {ui::text(subtitle, Type::BodyLarge, pal.on_background).margin((0.0, 16.0, 0.0, 8.0))}
                    {favorites_grid(store, cards, width)}
                }
            }
            Grid { Grid.row: 2, background: pal.surface, column_definitions: [star(1.0), star(1.0)], column_spacing: 16.0, padding: (16.0, 24.0),
                {cancel}
                {submit}
            }
        }
    }
}
