//! One module per screen.

pub mod cooking;
pub mod favorites;
pub mod filters;
pub mod home;
pub mod login;
pub mod main;
pub mod map;
pub mod notifications;
pub mod profile;
pub mod recipe;
pub mod search;
pub mod settings;
pub mod welcome;

use crate::icons::Icon;
use crate::store::Store;
use crate::ui;
use ferroui_base::layout::VerticalAlignment;
use ferroui_controls::primitives::ScrollBarVisibility;
use ferroui_view::prelude::*;

/// A page title with a back button when there is somewhere to go back to, and actions on
/// the right.
pub fn top_bar(store: Store, title: &str, actions: Vec<Element>) -> Element {
    let pal = store.pal();
    let back = store.can_go_back();
    let title = title.to_string();
    rsx! {
        Grid { column_definitions: [auto(), star(1.0), auto()], min_height: 56.0, margin: (8.0, 8.0, 8.0, 0.0),
            if back {
                {ui::icon_button(pal, Icon::Back, "Back", move || store.back()).name("Back")}
            }
            Border { Grid.column: 1, margin: (if back { 4.0 } else { 12.0 }, 0.0, 0.0, 0.0), vertical_alignment: VerticalAlignment::Center,
                {ui::heading(title, 22.0, pal.text)}
            }
            StackPanel { Grid.column: 2, orientation: ferroui_base::layout::Orientation::Horizontal, spacing: 4.0, {actions} }
        }
    }
}

/// Vertical scrolling for a page body.
pub fn scroll(child: Element) -> Element {
    rsx! {
        ScrollViewer { horizontal_scroll_bar_visibility: ScrollBarVisibility::Disabled, {child} }
    }
}

/// Sideways scrolling for a row of cards.
pub fn hscroll(child: Element) -> Element {
    rsx! {
        ScrollViewer { horizontal_scroll_bar_visibility: ScrollBarVisibility::Auto, vertical_scroll_bar_visibility: ScrollBarVisibility::Disabled,
            {child}
        }
    }
}

/// Columns for a grid of cards at the current width.
pub fn columns(width: f64, min: f64) -> usize {
    ((width / min).floor() as usize).clamp(1, 4)
}
