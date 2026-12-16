//! Uno's ProfilePage, in the drawer: the picture, name and description, the three counts, and
//! the user's recipes. Settings opens from it for the current user.

use crate::icons::Icon;
use crate::store::{use_store, Sheet};
use crate::ui::{self, NavStart, Type};
use ferroui_base::layout::HorizontalAlignment;
use ferroui_base::media::TextAlignment;
use ferroui_controls::primitives::ScrollBarVisibility;
use ferroui_view::prelude::*;

pub const NO_RECIPES: &str = "You haven't created any recipes yet. Share your culinary creativity with the community! Click on 'Create Recipe' to start sharing your own delicious dishes. Your recipe might be the next big hit!";

fn count(pal: crate::theme::Palette, n: u32, label: &str) -> Element {
    rsx! {
        StackPanel { spacing: 4.0,
            {ui::text(n.to_string(), Type::TitleMedium, pal.on_surface).text_alignment(TextAlignment::Center)}
            {ui::text(label.to_string(), Type::BodySmall, pal.on_surface_medium()).text_alignment(TextAlignment::Center)}
        }
    }
}

#[component(rerender)]
pub fn Profile(user: u32) -> Element {
    let store = use_store();
    let pal = store.pal();
    let _ = store.favourites.get();
    let current = user == store.catalogue.current_user;
    let u = store.user(user);
    let recipes = store.catalogue.by_author(user);
    let commands = if current { vec![ui::command(store, Icon::Settings, "Settings", move || store.open(Sheet::Settings))] } else { vec![] };
    // The drawer's width, less the margins.
    let width = {
        let w = store.width.get();
        let panel = if w >= crate::store::WIDE { w * if w > crate::store::WIDEST { 0.33 } else { 0.66 } } else { w };
        panel - 32.0
    };
    let list = if recipes.is_empty() {
        ui::empty_state(
            store,
            "empty_box",
            (72.0, 72.0),
            "No Recipes Created",
            NO_RECIPES,
            Some(ui::text_button(pal, "Create Recipe", Some(Icon::Add), || {}).into()),
        )
    } else {
        let cards = recipes.iter().map(|&id| ui::recipe_card(store, store.catalogue.recipe(id))).collect();
        rsx! { Border { margin: (16.0, 0.0, 16.0, 16.0), {ui::grid(cards, width, 155.0, 2, 10.0)} } }
    };
    rsx! {
        Grid { name: "ProfilePage", row_definitions: [auto(), star(1.0)],
            {ui::nav_bar(store, NavStart::Close("Profile".into()), commands)}
            ScrollViewer { Grid.row: 1, horizontal_scroll_bar_visibility: ScrollBarVisibility::Disabled,
                StackPanel {
                    Border { background: pal.surface, padding: 32.0,
                        StackPanel { spacing: 24.0,
                            StackPanel { spacing: 16.0,
                                Border { horizontal_alignment: HorizontalAlignment::Center, {ui::person_picture(&u.image, 88.0)} }
                                StackPanel { spacing: 4.0,
                                    {ui::text(u.name.clone(), Type::TitleMedium, pal.on_surface).text_alignment(TextAlignment::Center)}
                                    {ui::text(u.description.clone(), Type::BodySmall, pal.on_surface_medium()).text_alignment(TextAlignment::Center)}
                                }
                            }
                            UniformGrid { columns: 3,
                                {count(pal, u.recipes, "Recipes")}
                                {count(pal, u.followers, "Followers")}
                                {count(pal, u.following, "Following")}
                            }
                        }
                    }
                    {ui::text("My Recipes", Type::BodyLarge, pal.on_background).margin(16.0)}
                    {list}
                }
            }
        }
    }
}
