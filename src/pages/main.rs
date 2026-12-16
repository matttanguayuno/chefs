//! Uno's MainPage: the region of Home, Search and Favorites (and the pages nested in it), with a
//! bottom tab bar when narrow and a 120 px vertical tab bar when wide.

use crate::icons::Icon;
use crate::pages;
use crate::store::{use_store, Route, Store, Tab};
use crate::ui;
use ferroui_base::layout::{HorizontalAlignment, VerticalAlignment};
use ferroui_view::prelude::*;

fn tab_icon(tab: Tab) -> Icon {
    match tab {
        Tab::Home => Icon::Home,
        Tab::Search => Icon::Search,
        Tab::Favorites => Icon::Heart,
    }
}

fn tab_items(store: Store, current: Tab, rail: bool) -> Vec<Element> {
    let pal = store.pal();
    let items = Tab::ALL
        .iter()
        .map(|&tab| {
            let b = ui::nav_item(pal, tab_icon(tab), tab.label(), tab == current, move || store.show_tab(tab)).padding((0.0, 12.0, 0.0, 16.0));
            if rail { b.horizontal_alignment(HorizontalAlignment::Stretch).into() } else { b.horizontal_alignment(HorizontalAlignment::Stretch).into() }
        })
        .collect();
    ui::keyed(items)
}

#[component(rerender)]
pub fn MainPage() -> Element {
    let store = use_store();
    let pal = store.pal();
    let tab = store.tab.get();
    let route = store.route();
    let content = match route {
        Route::Recipe(id) => rsx! { pages::recipe::RecipePage { id } },
        Route::Cooking(id) => rsx! { pages::cooking::Cooking { id } },
        Route::Cookbook(id) => rsx! { pages::favorites::CookbookPage { id } },
        Route::CookbookEditor(id) => rsx! { pages::favorites::CookbookEditor { id } },
        Route::Map => rsx! { pages::map::MapPage {} },
        _ => match tab {
            Tab::Home => rsx! { pages::home::Home {} },
            Tab::Search => rsx! { pages::search::SearchPage {} },
            Tab::Favorites => rsx! { pages::favorites::FavoritesPage {} },
        },
    };
    let key = if route == Route::Main { format!("{tab:?}") } else { route.key() };
    let content = rsx! { Border { key, {content} } };
    if store.wide() {
        let items = tab_items(store, tab, true);
        rsx! {
            Grid { column_definitions: [px(120.0), star(1.0)],
                Border { name: "Rail", background: pal.surface,
                    StackPanel { spacing: 24.0, vertical_alignment: VerticalAlignment::Center, {items} }
                }
                Border { Grid.column: 1, {content} }
            }
        }
    } else {
        let items = tab_items(store, tab, false);
        rsx! {
            Grid { row_definitions: [star(1.0), auto()],
                {content}
                Border { Grid.row: 1, name: "BottomBar", background: pal.surface,
                    UniformGrid { columns: 3, {items} }
                }
            }
        }
    }
}
