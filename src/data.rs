//! The catalogue, from embedded JSON. An API can replace this module later.

use crate::model::{Catalogue, Cookbook, Notification, NotificationData, RecipeId};
use chrono::NaiveDateTime;
use serde::Deserialize;
use std::sync::OnceLock;

const CATALOGUE_JSON: &str = include_str!("../assets/data/catalogue.json");

#[derive(Deserialize)]
struct CookbookData {
    id: u32,
    name: String,
    recipes: Vec<RecipeId>,
}

#[derive(Deserialize)]
struct Seed {
    #[serde(flatten)]
    catalogue: Catalogue,
    notifications: Vec<NotificationData>,
    cookbooks: Vec<CookbookData>,
    favourites: Vec<RecipeId>,
}

fn seed() -> &'static Seed {
    static SEED: OnceLock<Seed> = OnceLock::new();
    SEED.get_or_init(|| serde_json::from_str(CATALOGUE_JSON).expect("the embedded catalogue parses"))
}

/// The recipes, categories and cooks.
pub fn catalogue() -> &'static Catalogue {
    &seed().catalogue
}

/// The id of the signed-in user in the sample data.
pub const ME: u32 = 1;

pub fn notifications(now: NaiveDateTime) -> Vec<Notification> {
    seed().notifications.iter().map(|n| Notification::from_data(n, now)).collect()
}

pub fn cookbooks() -> Vec<Cookbook> {
    seed().cookbooks.iter().map(|c| Cookbook { id: c.id, name: c.name.clone(), recipes: c.recipes.clone() }).collect()
}

pub fn favourites() -> Vec<RecipeId> {
    seed().favourites.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn the_catalogue_is_consistent() {
        let c = catalogue();
        assert!(c.recipes.len() >= 20);
        let ids: HashSet<_> = c.recipes.iter().map(|r| r.id).collect();
        assert_eq!(ids.len(), c.recipes.len(), "recipe ids are unique");
        for r in &c.recipes {
            c.category(r.category);
            c.user(r.author);
            assert!(!r.steps.is_empty(), "{} has steps", r.name);
            assert!(r.serves >= 1, "{} serves someone", r.name);
            let names: HashSet<_> = r.ingredients.iter().map(|i| i.name.as_str()).collect();
            for s in &r.steps {
                for i in &s.ingredients {
                    assert!(names.contains(i.as_str()), "{}: step ingredient {i} is listed", r.name);
                }
            }
            for review in &r.reviews {
                c.user(review.author);
                assert!(!review.likes.contains(&ME) && !review.dislikes.contains(&ME), "the user's own vote starts empty");
            }
        }
        for f in favourites() {
            assert!(ids.contains(&f));
        }
        for book in cookbooks() {
            for r in book.recipes {
                assert!(favourites().contains(&r), "cookbooks hold favourites");
            }
        }
        assert!(c.categories.iter().all(|cat| c.recipes.iter().any(|r| r.category == cat.id)), "no empty category");
    }
}
