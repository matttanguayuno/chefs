//! Uno's WelcomePage: three pages with a picture, the logo, a title and a description, the pips,
//! Previous and Next, and Skip to the login.

use crate::images;
use crate::store::{use_store, Route};
use crate::ui::{self, Type};
use ferroui_base::layout::HorizontalAlignment;
use ferroui_base::media::{Stretch, TextAlignment};
use ferroui_view::prelude::*;

/// The three pages: picture, title, description (WelcomePage.xaml).
pub const PAGES: [(&str, &str, &str); 3] = [
    (
        "first_splash_screen",
        "Welcome to your App!",
        "Embark on a delightful coding journey as you discover, create, and share awesome script tailored to your app and project preferences.",
    ),
    (
        "second_splash_screen",
        "Explore Thousands of Recipes",
        "Find your next culinary adventure or last minute lunch from our vast collection of diverse and mouth-watering recipes.",
    ),
    (
        "third_splash_screen",
        "Personalize Your Recipe Journey",
        "Create your own recipe collections, cookbooks, follow other foodies, and share your creations with the Chefs community.",
    ),
];

#[component(rerender)]
pub fn Welcome() -> Element {
    let store = use_store();
    let pal = store.pal();
    let wide = store.wide();
    let page = use_signal(|| 0usize);
    let at = page.get();
    let (picture, title, description) = PAGES[at];
    let view = rsx! {
        StackPanel { spacing: 24.0, key: at.to_string(),
            if !wide {
                Image { source: images::welcome(picture), height: 270.0, stretch: Stretch::UniformToFill }
            }
            StackPanel { spacing: 24.0,
                {ui::logo_with_icon(store)}
                {ui::text(title, Type::TitleLarge, pal.on_surface).margin((32.0, 0.0)).text_alignment(TextAlignment::Center)}
                {ui::text(description, Type::TitleMedium, pal.on_surface).margin((32.0, 0.0)).text_alignment(TextAlignment::Center)}
            }
        }
    };
    let controls = rsx! {
        StackPanel { spacing: 16.0, margin: (32.0, 0.0, 32.0, 15.0),
            Border { margin: (0.0, 0.0, 0.0, 10.0), {ui::pips(pal, PAGES.len(), at)} }
            Grid { column_definitions: [star(1.0), star(1.0)], column_spacing: 16.0,
                {ui::outlined_button(pal, "Previous", at > 0, move || page.set(at.saturating_sub(1))).horizontal_alignment(HorizontalAlignment::Stretch)}
                {ui::primary_button(pal, "Next", at + 1 < PAGES.len(), move || page.set((at + 1).min(PAGES.len() - 1)))
                    .horizontal_alignment(HorizontalAlignment::Stretch).set(Grid::column_property(), 1)}
            }
            {ui::text_button(pal, "Skip", None, move || store.reset_to(Route::Login)).name("SkipButton").corner_radius(4.0).padding((12.0, 20.0))
                .horizontal_alignment(HorizontalAlignment::Stretch)}
        }
    };
    let column = rsx! {
        Grid { row_definitions: [star(1.0), auto()],
            ScrollViewer { {view} }
            Border { Grid.row: 1, {controls} }
        }
    };
    if wide {
        rsx! {
            Grid { name: "WelcomePage", background: pal.surface, column_definitions: [star(1.0), star(1.0)],
                Image { source: images::welcome(&format!("wide_{picture}")), stretch: Stretch::UniformToFill }
                Border { Grid.column: 1, {column} }
            }
        }
    } else {
        rsx! { Border { name: "WelcomePage", background: pal.surface, {column} } }
    }
}
