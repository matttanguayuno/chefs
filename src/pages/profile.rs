//! A profile, the user's own or another cook's: counts, recipes, and Settings for one's own.

use crate::fonts;
use crate::icons::Icon;
use crate::pages::{scroll, settings::sheet_header};
use crate::store::{use_store, Sheet};
use crate::ui::{self, Kind};
use ferroui_base::layout::{HorizontalAlignment, VerticalAlignment};
use ferroui_base::media::{FontWeight, TextAlignment};
use ferroui_view::prelude::*;

#[component(rerender)]
pub fn Profile(user: u32) -> Element {
    let store = use_store();
    let pal = store.pal();
    let mine = store.me.with(|m| m.id) == user;
    let u = store.catalogue.user(user);
    let name = store.user_name(user);
    let bio = u.bio.clone();
    let recipes = store.catalogue.by_author(user);
    let count = |n: String, what: &str| {
        let what = what.to_string();
        rsx! { StackPanel { spacing: 2.0,
            TextBlock { text: n, font_family: fonts::heading(), font_weight: FontWeight::ExtraBold, font_size: 22.0, foreground: pal.text,
                horizontal_alignment: HorizontalAlignment::Center }
            TextBlock { text: what, font_family: fonts::body(), font_size: 13.0, foreground: pal.muted, horizontal_alignment: HorizontalAlignment::Center } } }
    };
    let favs = store.favourites.get().len();
    let rows: Vec<Element> = recipes.iter().map(|id| ui::recipe_row(store, store.catalogue.recipe(*id))).collect();
    let rows = crate::ui::keyed(rows);
    let has_rows = !rows.is_empty();
    let body = rsx! {
        StackPanel { spacing: 18.0, margin: (24.0, 0.0, 24.0, 24.0),
            StackPanel { spacing: 10.0, horizontal_alignment: HorizontalAlignment::Center,
                Border { horizontal_alignment: HorizontalAlignment::Center, {ui::avatar(&name, 96.0)} }
                TextBlock { name: "ProfileName", text: name.clone(), font_family: fonts::heading(), font_weight: FontWeight::ExtraBold, font_size: 24.0,
                    foreground: pal.text, horizontal_alignment: HorizontalAlignment::Center }
                TextBlock { text: bio, font_family: fonts::body(), font_size: 14.0, foreground: pal.muted, text_alignment: TextAlignment::Center,
                    text_wrapping: ferroui_base::media::TextWrapping::Wrap, max_width: 320.0 }
            }
            Border { background: pal.sunken, corner_radius: 18.0, padding: 14.0,
                UniformGrid { columns: 3,
                    {count(recipes.len().to_string(), "Recipes")}
                    {count(if mine { favs.to_string() } else { u.followers.to_string() }, if mine { "Favourites" } else { "Followers" })}
                    {count(u.following.to_string(), "Following")}
                }
            }
            if mine {
                {ui::button_el(pal, Kind::Secondary, "Settings", Some(Icon::Gear), true, move || store.open(Sheet::Settings)).name("OpenSettings")
                    .horizontal_alignment(HorizontalAlignment::Stretch)}
            }
            {ui::label(if mine { "Your recipes".to_string() } else { format!("Recipes by {}", name.split_whitespace().next().unwrap_or("")) }, 16.0, pal.text, FontWeight::Bold)}
            if has_rows {
                StackPanel { name: "ProfileRecipes", spacing: 6.0, {rows} }
            } else {
                Border { vertical_alignment: VerticalAlignment::Top,
                    {ui::body(if mine { "You haven't shared a recipe yet." } else { "No recipes yet." }, 14.0, pal.muted)} }
            }
        }
    };
    rsx! {
        Grid { row_definitions: [auto(), star(1.0)],
            {sheet_header(store, if mine { "Your profile" } else { "Profile" })}
            Border { Grid.row: 1, {scroll(body)} }
        }
    }
}
