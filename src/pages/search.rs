//! Uno's SearchPage: the search box, the count, Clear filters and Filters, and the results grid.

use crate::icons::Icon;
use crate::model::{Group, SearchFilter};
use crate::pages::home::tab_nav_bar;
use crate::store::{use_store, Sheet};
use crate::ui::{self, Type};
use ferroui_base::layout::{Orientation, VerticalAlignment};
use ferroui_controls::primitives::ScrollBarVisibility;
use ferroui_view::prelude::*;

pub const NO_RESULTS: &str = "We couldn't find any recipes matching your search. Try adjusting your keywords or filters, or explore our popular categories to discover something delicious!";

#[component(rerender)]
pub fn SearchPage() -> Element {
    let store = use_store();
    let pal = store.pal();
    let wide = store.wide();
    let _ = store.favourites.get();
    let results = store.results();
    let has_filter = store.filter.with(|f| f.has_filter());
    let width = store.width.get() - if wide { 120.0 + 80.0 } else { 32.0 };
    let list = if results.is_empty() {
        ui::empty_state(
            store,
            "empty_box",
            (72.0, 72.0),
            "No Results Found",
            NO_RESULTS,
            Some(
                ui::text_button(pal, "View popular recipes", Some(Icon::StarOutline), move || {
                    store.search_with(SearchFilter { group: Some(Group::Popular), ..Default::default() })
                })
                .into(),
            ),
        )
    } else {
        let cards: Vec<Element> = results.iter().map(|&id| ui::recipe_card(store, store.catalogue.recipe(id))).collect();
        let (min, max, spacing) = if wide { (240.0, 8, 16.0) } else { (155.0, 2, 8.0) };
        let grid = ui::grid(cards, width, min, max, spacing);
        rsx! {
            ScrollViewer { vertical_scroll_bar_visibility: ScrollBarVisibility::Hidden,
                Border { margin: if wide { (40.0, 0.0, 40.0, 40.0) } else { (16.0, 0.0, 16.0, 16.0) }, {grid} }
            }
        }
    };
    let clear = if has_filter {
        ui::text_button(pal, "Clear filters", Some(Icon::Close), move || store.filter.set(SearchFilter::default())).margin((0.0, 0.0, 8.0, 0.0)).into()
    } else {
        Element::Empty
    };
    rsx! {
        Grid { name: "SearchPage", row_definitions: [auto(), auto(), star(1.0)],
            {tab_nav_bar(store)}
            StackPanel { Grid.row: 1, spacing: 24.0, margin: if wide { (40.0, 40.0, 40.0, 24.0) } else { (16.0, 24.0, 16.0, 24.0) },
                {ui::text_field(pal, store.term, "Search", Some((Icon::Search, pal.on_surface_medium()))).corner_radius(28.0)}
                Grid { column_definitions: [star(1.0), auto()],
                    {ui::text(format!("{} results", results.len()), Type::BodyLarge, pal.on_background).vertical_alignment(VerticalAlignment::Center)}
                    StackPanel { Grid.column: 1, orientation: Orientation::Horizontal,
                        {clear}
                        {ui::text_button(pal, "Filters", Some(Icon::Tune), move || store.open(Sheet::Filters)).name("FiltersButton")}
                    }
                }
            }
            Border { Grid.row: 2, {list} }
        }
    }
}
