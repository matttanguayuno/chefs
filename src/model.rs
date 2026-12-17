//! The domain, as Uno Chefs has it: recipes, cooks, categories, cookbooks, notifications, and
//! the rules of search and of the labels. No user interface here.

use chrono::{Duration, NaiveDate, NaiveDateTime};
use serde::Deserialize;

pub type RecipeId = u32;
pub type UserId = u32;
pub type CategoryId = u32;
pub type CookbookId = u32;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Category {
    pub id: CategoryId,
    pub name: String,
    pub color: String,
    /// The file stem of its picture under assets/images/categories.
    pub icon: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct User {
    pub id: UserId,
    pub name: String,
    pub description: String,
    pub email: String,
    pub phone: String,
    pub followers: u32,
    pub following: u32,
    /// The number of recipes shown on cards and the profile (Uno's `Recipes` field).
    pub recipes: u32,
    /// The file stem of the photo under assets/images/profiles.
    pub image: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash)]
#[serde(from = "u8")]
pub enum Difficulty {
    Beginner,
    Intermediate,
    Difficult,
}

impl From<u8> for Difficulty {
    fn from(value: u8) -> Self {
        match value {
            0 => Difficulty::Beginner,
            1 => Difficulty::Intermediate,
            _ => Difficulty::Difficult,
        }
    }
}

impl Difficulty {
    pub const ALL: [Difficulty; 3] = [Difficulty::Beginner, Difficulty::Intermediate, Difficulty::Difficult];
    pub fn label(self) -> &'static str {
        match self {
            Difficulty::Beginner => "Beginner",
            Difficulty::Intermediate => "Intermediate",
            Difficulty::Difficult => "Difficult",
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Ingredient {
    pub name: String,
    pub quantity: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Step {
    pub number: u32,
    pub name: String,
    pub description: String,
    pub seconds: u32,
    pub cookware: Vec<String>,
    pub ingredients: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Review {
    pub author: UserId,
    /// The name and photo as the review carries them.
    pub name: String,
    pub image: String,
    pub date: NaiveDate,
    pub text: String,
    pub likes: Vec<UserId>,
    pub dislikes: Vec<UserId>,
}

/// Grams per serving and the reference for the chart. Uno's API gives every recipe the same.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nutrition {
    pub protein: f64,
    pub protein_base: f64,
    pub carbs: f64,
    pub carbs_base: f64,
    pub fat: f64,
    pub fat_base: f64,
}

pub const NUTRITION: Nutrition =
    Nutrition { protein: 30.0, protein_base: 110.0, carbs: 101.0, carbs_base: 300.0, fat: 30.0, fat_base: 75.0 };

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Recipe {
    pub id: RecipeId,
    pub name: String,
    pub author: UserId,
    pub category: CategoryId,
    /// The cooking time in seconds.
    pub seconds: u32,
    pub difficulty: Difficulty,
    pub serves: u8,
    /// As Uno writes it: "250 kcal".
    pub calories: String,
    pub details: String,
    pub date: NaiveDate,
    /// The file stem of the photo under assets/images/recipes.
    pub image: String,
    pub ingredients: Vec<Ingredient>,
    pub steps: Vec<Step>,
    pub reviews: Vec<Review>,
}

/// Hours and minutes of a duration, as .NET's TimeSpan `Hours` and `Minutes` give them.
fn hours_minutes(seconds: u32) -> (u32, u32) {
    ((seconds / 3600) % 24, (seconds / 60) % 60)
}

impl Recipe {
    /// Uno's `TimeCal`: "16 mins • 250 kcal", or "1 hour 45 mins • …" past an hour.
    pub fn time_cal(&self) -> String {
        let (h, m) = hours_minutes(self.seconds);
        if self.seconds > 3600 {
            format!("{h} hour {m} mins • {}", self.calories)
        } else {
            format!("{m} mins • {}", self.calories)
        }
    }

    /// Uno's `TimeSpanToStringConverter`, for the recipe's facts: " 10 mins", "1 hour. 45 mins".
    pub fn cook_time(&self) -> String {
        let (h, m) = hours_minutes(self.seconds);
        let hours = if h > 0 { format!("{h} hour.") } else { String::new() };
        let minutes = if m > 0 { format!("{m} mins") } else { String::new() };
        format!("{hours} {minutes}")
    }

    /// The calories without their unit, for the chart: "350 kcal" gives "350".
    pub fn calories_amount(&self) -> String {
        let n = self.calories.chars().count();
        if n > 4 {
            self.calories.chars().take(n - 4).collect::<String>().trim().to_string()
        } else {
            self.calories.clone()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    Popular,
    Trending,
    Recent,
}

impl Group {
    pub const ALL: [Group; 3] = [Group::Popular, Group::Trending, Group::Recent];
    pub fn label(self) -> &'static str {
        match self {
            Group::Popular => "Popular",
            Group::Trending => "Trending",
            Group::Recent => "Recent",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TimeLimit {
    Under15,
    Under30,
    Under60,
}

impl TimeLimit {
    pub const ALL: [TimeLimit; 3] = [TimeLimit::Under15, TimeLimit::Under30, TimeLimit::Under60];
    pub fn minutes(self) -> u32 {
        match self {
            TimeLimit::Under15 => 15,
            TimeLimit::Under30 => 30,
            TimeLimit::Under60 => 60,
        }
    }
    /// Uno's `CookingTimeFormatter`: "15 min".
    pub fn label(self) -> String {
        format!("{} min", self.minutes())
    }
}

/// The serving counts the filter offers.
pub const SERVES: [u8; 5] = [1, 2, 3, 4, 5];

/// The filters of a search. Each is single-or-none; every one that is set must match.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SearchFilter {
    pub group: Option<Group>,
    pub category: Option<CategoryId>,
    pub time: Option<TimeLimit>,
    pub difficulty: Option<Difficulty>,
    pub serves: Option<u8>,
}

impl SearchFilter {
    pub fn has_filter(&self) -> bool {
        *self != SearchFilter::default()
    }

    /// Uno's `SearchFilter.Match`. The group is not checked here: it picks where a search starts.
    pub fn matches(&self, recipe: &Recipe) -> bool {
        self.difficulty.is_none_or(|d| d == recipe.difficulty)
            && self.time.is_none_or(|t| recipe.seconds < t.minutes() * 60)
            && self.category.is_none_or(|c| c == recipe.category)
            && self.serves.is_none_or(|s| s == recipe.serves)
    }
}

#[derive(Debug, Deserialize)]
pub struct Catalogue {
    pub users: Vec<User>,
    pub categories: Vec<Category>,
    pub recipes: Vec<Recipe>,
    pub current_user: UserId,
}

impl Catalogue {
    pub fn recipe(&self, id: RecipeId) -> &Recipe {
        self.recipes.iter().find(|r| r.id == id).expect("a recipe of the catalogue")
    }

    pub fn user(&self, id: UserId) -> &User {
        self.users.iter().find(|u| u.id == id).expect("a user of the catalogue")
    }

    pub fn category(&self, id: CategoryId) -> &Category {
        self.categories.iter().find(|c| c.id == id).expect("a category of the catalogue")
    }

    /// Every category with its number of recipes, in the file's order.
    pub fn categories_with_counts(&self) -> Vec<(&Category, usize)> {
        self.categories.iter().map(|c| (c, self.recipes.iter().filter(|r| r.category == c.id).count())).collect()
    }

    /// Uno's API: the first 10 recipes of the file.
    pub fn trending(&self) -> Vec<RecipeId> {
        self.recipes.iter().take(10).map(|r| r.id).collect()
    }

    /// Uno's mock API (MockRecipeEndpoints), which the app runs on: the first 10 recipes of the
    /// file, the same as trending. Uno's server returns 15, but the app never calls it.
    pub fn popular(&self) -> Vec<RecipeId> {
        self.recipes.iter().take(10).map(|r| r.id).collect()
    }

    /// The 7 newest, ties in file order.
    pub fn recent(&self) -> Vec<RecipeId> {
        let mut all: Vec<&Recipe> = self.recipes.iter().collect();
        all.sort_by(|a, b| b.date.cmp(&a.date));
        all.into_iter().take(7).map(|r| r.id).collect()
    }

    pub fn all(&self) -> Vec<RecipeId> {
        self.recipes.iter().map(|r| r.id).collect()
    }

    pub fn by_author(&self, user: UserId) -> Vec<RecipeId> {
        self.recipes.iter().filter(|r| r.author == user).map(|r| r.id).collect()
    }

    /// Every cook but the signed-in user, in the file's order.
    pub fn popular_creators(&self) -> Vec<UserId> {
        self.users.iter().filter(|u| u.id != self.current_user).map(|u| u.id).collect()
    }

    /// Uno's search: start from the group (or everything), keep names or category names that
    /// contain the text, then apply the other filters.
    pub fn search(&self, term: &str, filter: &SearchFilter) -> Vec<RecipeId> {
        let start = match filter.group {
            Some(Group::Popular) => self.popular(),
            Some(Group::Trending) => self.trending(),
            Some(Group::Recent) => self.recent(),
            None => self.all(),
        };
        let needle = term.to_lowercase();
        start
            .into_iter()
            .map(|id| self.recipe(id))
            .filter(|r| {
                term.trim().is_empty()
                    || r.name.to_lowercase().contains(&needle)
                    || self.category(r.category).name.to_lowercase().contains(&needle)
            })
            .filter(|r| filter.matches(r))
            .map(|r| r.id)
            .collect()
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Notification {
    pub title: String,
    pub description: String,
    pub read: bool,
    pub date: NaiveDate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DayGroup {
    Today,
    Yesterday,
    Older,
}

impl DayGroup {
    pub fn label(self) -> &'static str {
        match self {
            DayGroup::Today => "Today",
            DayGroup::Yesterday => "Yesterday",
            DayGroup::Older => "Older",
        }
    }
}

/// Uno's `GroupedNotification`: today's date, yesterday's date, or before this time yesterday.
/// A notification of yesterday is in Yesterday and, being before this time yesterday, in Older
/// too, as in Uno.
pub fn group_notifications(items: &[Notification], now: NaiveDateTime) -> Vec<(DayGroup, Vec<Notification>)> {
    let today = now.date();
    let yesterday = (now - Duration::days(1)).date();
    let cutoff = now - Duration::days(1);
    let pick = |keep: &dyn Fn(&Notification) -> bool| items.iter().filter(|n| keep(n)).cloned().collect::<Vec<_>>();
    let groups = [
        (DayGroup::Today, pick(&|n| n.date == today)),
        (DayGroup::Yesterday, pick(&|n| n.date == yesterday)),
        (DayGroup::Older, pick(&|n| n.date.and_hms_opt(0, 0, 0).unwrap() < cutoff)),
    ];
    groups.into_iter().filter(|(_, list)| !list.is_empty()).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReadFilter {
    All,
    Unread,
    Read,
}

impl ReadFilter {
    pub const ALL: [ReadFilter; 3] = [ReadFilter::All, ReadFilter::Unread, ReadFilter::Read];
    pub fn label(self) -> &'static str {
        match self {
            ReadFilter::All => "All",
            ReadFilter::Unread => "Unread",
            ReadFilter::Read => "Read",
        }
    }
    pub fn keeps(self, read: bool) -> bool {
        match self {
            ReadFilter::All => true,
            ReadFilter::Unread => !read,
            ReadFilter::Read => read,
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Cookbook {
    pub id: CookbookId,
    pub name: String,
    pub owner: UserId,
    pub recipes: Vec<RecipeId>,
}

/// Uno's rule for saving a cookbook: a name and at least one recipe.
pub fn can_save_cookbook(name: &str, recipes: &[RecipeId]) -> bool {
    !name.trim().is_empty() && !recipes.is_empty()
}

pub const COOKBOOK_ERROR: (&str, &str) = ("Error", "Please write a cookbook name and select one recipe.");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vote {
    Like,
    Dislike,
}

/// Pressing a thumb: the same thumb again takes the vote back, the other one changes it.
pub fn next_vote(current: Option<Vote>, pressed: Vote) -> Option<Vote> {
    if current == Some(pressed) {
        None
    } else {
        Some(pressed)
    }
}

/// The counts of a review with the user's vote: the others' votes plus the user's.
pub fn vote_counts(review: &Review, me: UserId, mine: Option<Vote>) -> (usize, usize) {
    let likes = review.likes.iter().filter(|u| **u != me).count();
    let dislikes = review.dislikes.iter().filter(|u| **u != me).count();
    (likes + usize::from(mine == Some(Vote::Like)), dislikes + usize::from(mine == Some(Vote::Dislike)))
}

/// The user's vote as the data has it.
pub fn initial_vote(review: &Review, me: UserId) -> Option<Vote> {
    if review.likes.contains(&me) {
        Some(Vote::Like)
    } else if review.dislikes.contains(&me) {
        Some(Vote::Dislike)
    } else {
        None
    }
}

/// Login needs a user name and a password; any will do (the sign-in is mocked, as in Uno).
pub fn can_login(user: &str, password: &str) -> bool {
    !user.trim().is_empty() && !password.trim().is_empty()
}

/// Uno's Settings keeps only digits in the phone number.
pub fn digits_only(text: &str) -> String {
    text.chars().filter(|c| c.is_ascii_digit()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalogue() -> &'static Catalogue {
        crate::data::catalogue()
    }

    fn named(name: &str) -> &'static Recipe {
        catalogue().recipes.iter().find(|r| r.name == name).unwrap()
    }

    #[test]
    fn labels_follow_uno() {
        assert_eq!(named("Avocado Toast").time_cal(), "16 mins • 250 kcal");
        let lasagna = named("Homemade lasagna");
        assert_eq!(lasagna.time_cal(), format!("1 hour 45 mins • {}", lasagna.calories));
        assert_eq!(named("Fresh Salad Thaid").cook_time(), " 10 mins");
        assert_eq!(lasagna.cook_time(), "1 hour. 45 mins");
        assert_eq!(named("Fresh Salad Thaid").calories_amount(), "350");
        assert_eq!(TimeLimit::Under15.label(), "15 min");
        assert_eq!(Difficulty::Difficult.label(), "Difficult");
    }

    #[test]
    fn groups_follow_uno_api() {
        let c = catalogue();
        assert_eq!(c.trending().len(), 10);
        assert_eq!(c.popular().len(), 10);
        assert_eq!(c.trending()[0], named("Avocado Toast").id);
        let recent: Vec<_> = c.recent().iter().map(|id| c.recipe(*id).name.clone()).collect();
        assert_eq!(&recent[..3], ["Avocado Toast", "Fresh Salad Thaid", "Avocado Salad"]);
        assert_eq!(recent.len(), 7);
        assert!(!c.popular_creators().contains(&c.current_user));
    }

    #[test]
    fn search_is_text_then_filters() {
        let c = catalogue();
        assert_eq!(c.search("", &SearchFilter::default()).len(), c.recipes.len());
        let salmon = c.search("SALMON", &SearchFilter::default());
        assert!(salmon.len() >= 3 && salmon.iter().all(|id| c.recipe(*id).name.to_lowercase().contains("salmon")));
        // Text matches the category name too.
        let snack = c.search("snack", &SearchFilter::default());
        assert!(!snack.is_empty() && snack.iter().all(|id| c.category(c.recipe(*id).category).name == "Snack"));
        let quick = SearchFilter { time: Some(TimeLimit::Under15), ..Default::default() };
        assert!(c.search("", &quick).iter().all(|id| c.recipe(*id).seconds < 900));
        let two = SearchFilter { serves: Some(2), ..Default::default() };
        assert!(c.search("", &two).is_empty(), "every Uno recipe serves 1");
        let recent = SearchFilter { group: Some(Group::Recent), ..Default::default() };
        assert_eq!(c.search("", &recent), c.recent());
    }

    #[test]
    fn notifications_group_by_date() {
        let n = |d: &str, read| Notification { title: "t".into(), description: "d".into(), read, date: d.parse().unwrap() };
        let now = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap().and_hms_opt(12, 0, 0).unwrap();
        let list = [n("2026-12-16", false), n("2026-12-15", true), n("2022-10-18", true)];
        let groups = group_notifications(&list, now);
        let names: Vec<_> = groups.iter().map(|(g, l)| (*g, l.len())).collect();
        assert_eq!(names, vec![(DayGroup::Today, 1), (DayGroup::Yesterday, 1), (DayGroup::Older, 2)]);
    }

    #[test]
    fn votes_toggle_and_count() {
        let r = &named("Fresh Salad Thaid").reviews[0];
        assert_eq!(vote_counts(r, 1, None), (3, 2));
        assert_eq!(vote_counts(r, 1, Some(Vote::Like)), (4, 2));
        assert_eq!(next_vote(Some(Vote::Like), Vote::Like), None);
        assert_eq!(next_vote(Some(Vote::Like), Vote::Dislike), Some(Vote::Dislike));
    }

    #[test]
    fn small_rules() {
        assert!(!can_login("a", " "));
        assert!(can_login("a", "b"));
        assert!(!can_save_cookbook(" ", &[1]));
        assert!(!can_save_cookbook("x", &[]));
        assert_eq!(digits_only("+1 (514) 555"), "1514555");
    }
}
