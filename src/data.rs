//! The catalogue, converted from Uno Chefs' AppData by tools/convert_uno.py and embedded.

use crate::model::{Catalogue, Cookbook, Notification, RecipeId};
use serde::Deserialize;
use std::sync::OnceLock;

const CHEFS_JSON: &str = include_str!("../assets/data/chefs.json");

#[derive(Deserialize)]
struct Seed {
    #[serde(flatten)]
    catalogue: Catalogue,
    notifications: Vec<Notification>,
    cookbooks: Vec<Cookbook>,
    favourites: Vec<RecipeId>,
}

fn seed() -> &'static Seed {
    static SEED: OnceLock<Seed> = OnceLock::new();
    SEED.get_or_init(|| serde_json::from_str(CHEFS_JSON).expect("the embedded catalogue parses"))
}

/// The recipes, categories and cooks.
pub fn catalogue() -> &'static Catalogue {
    &seed().catalogue
}

pub fn notifications() -> Vec<Notification> {
    seed().notifications.clone()
}

/// The cookbooks the user saved.
pub fn cookbooks() -> Vec<Cookbook> {
    seed().cookbooks.clone()
}

/// The user's saved recipes, in Uno's order.
pub fn favourites() -> Vec<RecipeId> {
    seed().favourites.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::images;

    #[test]
    fn the_catalogue_is_consistent_and_every_picture_exists() {
        let c = catalogue();
        assert_eq!(c.recipes.len(), 33);
        assert_eq!(c.user(c.current_user).name, "James Bondi");
        for r in &c.recipes {
            c.user(r.author);
            c.category(r.category);
            assert!(images::embedded("recipe", &r.image), "{}", r.image);
            for review in &r.reviews {
                assert!(images::embedded("profile", &review.image), "{}", review.image);
            }
        }
        for u in &c.users {
            assert!(images::embedded("profile", &u.image), "{}", u.image);
        }
        for cat in &c.categories {
            assert!(images::embedded("category", &cat.icon), "{}", cat.icon);
        }
        for b in cookbooks() {
            b.recipes.iter().for_each(|id| {
                c.recipe(*id);
            });
        }
        favourites().iter().for_each(|id| {
            c.recipe(*id);
        });
    }
}
