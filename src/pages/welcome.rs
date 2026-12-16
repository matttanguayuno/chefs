//! Three introduction pages, then Login.

use crate::fonts;
use crate::icons::{icon, Icon};
use crate::store::{use_store, Route};
use crate::ui::{self, Kind};
use ferroui_base::layout::{HorizontalAlignment, Orientation, VerticalAlignment};
use ferroui_base::media::{FontWeight, TextAlignment, TextWrapping};
use ferroui_view::prelude::*;

const PAGES: [(&str, &str, Icon, u32); 3] = [
    ("Cook what you love", "Hundreds of tried recipes from home cooks, sorted by time, skill and how many you're feeding.", Icon::Utensils, 11),
    ("Save it for later", "Heart a recipe to keep it, then gather favourites into cookbooks for weeknights, weekends or anything else.", Icon::Heart, 19),
    ("Cook step by step", "Follow one step at a time with a timer for each, so your hands stay in the bowl and not on the screen.", Icon::Clock, 10),
];

#[component(rerender)]
pub fn Welcome() -> Element {
    let store = use_store();
    let pal = store.pal();
    let index = use_signal(|| 0usize);
    let i = index.get();
    let (title, text, glyph, art) = PAGES[i];
    let last = i == PAGES.len() - 1;
    let recipe = store.catalogue.recipe(art);
    let dots: Vec<Element> = (0..PAGES.len())
        .map(|d| rsx! { Border { width: if d == i { 24.0 } else { 8.0 }, height: 8.0, corner_radius: 4.0,
            background: if d == i { pal.primary } else { pal.border } } })
        .collect();
    let dots = crate::ui::keyed(dots);
    rsx! {
        Grid { row_definitions: [star(1.0), auto()], max_width: 520.0, margin: 24.0,
            StackPanel { spacing: 20.0, vertical_alignment: VerticalAlignment::Center,
                Grid { height: 260.0,
                    {ui::dish(recipe, 32.0)}
                    Border { width: 76.0, height: 76.0, corner_radius: 38.0, background: pal.accent, margin: 16.0,
                        horizontal_alignment: HorizontalAlignment::Left, vertical_alignment: VerticalAlignment::Bottom,
                        Border { horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center,
                            {icon(glyph, 36.0, pal.on_accent)} }
                    }
                }
                StackPanel { orientation: Orientation::Horizontal, spacing: 6.0, horizontal_alignment: HorizontalAlignment::Center, {dots} }
                TextBlock { name: "WelcomeTitle", text: title, font_family: fonts::heading(), font_weight: FontWeight::ExtraBold, font_size: 32.0,
                    foreground: pal.text, text_alignment: TextAlignment::Center, text_wrapping: TextWrapping::Wrap }
                TextBlock { text, font_family: fonts::body(), font_size: 17.0, foreground: pal.muted, line_height: 25.0,
                    text_alignment: TextAlignment::Center, text_wrapping: TextWrapping::Wrap }
            }
            Grid { Grid.row: 1, column_definitions: [star(1.0), auto(), auto()], margin: (0.0, 16.0, 0.0, 0.0),
                if i > 0 {
                    {ui::button_el(pal, Kind::Quiet, "Previous", None, true, move || index.update(|i| *i -= 1)).name("Previous")
                        .horizontal_alignment(HorizontalAlignment::Left)}
                }
                if !last {
                    Border { Grid.column: 1, margin: (0.0, 0.0, 8.0, 0.0),
                        {ui::button_el(pal, Kind::Quiet, "Skip", None, true, move || store.reset_to(Route::Login)).name("Skip")} }
                }
                Border { Grid.column: 2,
                    {ui::button_el(pal, Kind::Primary, if last { "Get started" } else { "Next" }, Some(Icon::Forward), true, move || {
                        if last { store.reset_to(Route::Login) } else { index.update(|i| *i += 1) }
                    }).name("Next")}
                }
            }
        }
    }
}
