//! The domain: recipes and what is done with them. No user interface here.

use chrono::{Duration, NaiveDate, NaiveDateTime};
use serde::Deserialize;

pub type RecipeId = u32;
pub type UserId = u32;
pub type CategoryId = u32;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Category {
    pub id: CategoryId,
    pub name: String,
    pub color: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct Place {
    /// Position on the drawn map, 0 to 1 across and down.
    pub x: f64,
    pub y: f64,
    /// Distance from the user.
    pub km: f64,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct User {
    pub id: UserId,
    pub name: String,
    pub bio: String,
    pub email: String,
    pub phone: String,
    pub followers: u32,
    pub following: u32,
    pub place: Option<Place>,
}

impl User {
    /// Up to two initials, for the avatar.
    pub fn initials(&self) -> String {
        initials(&self.name)
    }
}

pub fn initials(name: &str) -> String {
    name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect::<String>().to_uppercase()
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(from = "u8")]
pub enum Difficulty {
    Beginner,
    Intermediate,
    Advanced,
}

impl From<u8> for Difficulty {
    fn from(value: u8) -> Self {
        match value {
            0 => Difficulty::Beginner,
            1 => Difficulty::Intermediate,
            _ => Difficulty::Advanced,
        }
    }
}

impl Difficulty {
    pub const ALL: [Difficulty; 3] = [Difficulty::Beginner, Difficulty::Intermediate, Difficulty::Advanced];
    pub fn label(self) -> &'static str {
        match self {
            Difficulty::Beginner => "Easy",
            Difficulty::Intermediate => "Medium",
            Difficulty::Advanced => "Hard",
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
    pub title: String,
    pub description: String,
    pub minutes: u32,
    pub cookware: Vec<String>,
    pub ingredients: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct Nutrition {
    /// Grams per serving.
    pub protein: f64,
    pub carbs: f64,
    pub fat: f64,
}

impl Nutrition {
    /// Daily reference amounts the chart measures against, in grams.
    pub const DAILY: Nutrition = Nutrition { protein: 50.0, carbs: 260.0, fat: 70.0 };

    /// Share of the daily reference, 0 to 1, for protein, carbs and fat.
    pub fn shares(&self) -> [f64; 3] {
        let d = Self::DAILY;
        [(self.protein / d.protein).min(1.0), (self.carbs / d.carbs).min(1.0), (self.fat / d.fat).min(1.0)]
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Review {
    pub author: UserId,
    pub days_ago: i64,
    pub text: String,
    /// Users who liked or disliked it, not counting the signed-in user.
    pub likes: Vec<UserId>,
    pub dislikes: Vec<UserId>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Recipe {
    pub id: RecipeId,
    pub name: String,
    pub category: CategoryId,
    pub author: UserId,
    pub minutes: u32,
    pub difficulty: Difficulty,
    pub serves: u8,
    pub calories: u32,
    pub date: NaiveDate,
    /// Three colours for the drawn illustration.
    pub colors: [String; 3],
    pub trending: bool,
    pub popularity: u32,
    pub ingredients: Vec<Ingredient>,
    pub steps: Vec<Step>,
    pub nutrition: Nutrition,
    pub reviews: Vec<Review>,
}

/// How long a recipe takes, as people say it.
pub fn duration_label(minutes: u32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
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
    pub fn label(self) -> String {
        format!("Under {} min", self.minutes())
    }
}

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
    pub fn is_empty(&self) -> bool {
        *self == SearchFilter::default()
    }

    /// How many filters are set.
    pub fn count(&self) -> usize {
        [self.group.is_some(), self.category.is_some(), self.time.is_some(), self.difficulty.is_some(), self.serves.is_some()]
            .into_iter()
            .filter(|set| *set)
            .count()
    }

    /// Whether `recipe` passes every filter that is set, except the group, which picks the
    /// starting list instead. The time limit is strict: under 15 excludes 15.
    pub fn matches(&self, recipe: &Recipe) -> bool {
        self.category.is_none_or(|c| recipe.category == c)
            && self.time.is_none_or(|t| recipe.minutes < t.minutes())
            && self.difficulty.is_none_or(|d| recipe.difficulty == d)
            && self.serves.is_none_or(|s| serves_matches(s, recipe.serves))
    }
}

/// The highest Serves option, which means that many or more.
pub const SERVES_MAX: u8 = 5;

/// Whether a recipe serving `serves` passes the Serves option `option` (5 means 5 or more).
pub fn serves_matches(option: u8, serves: u8) -> bool {
    if option >= SERVES_MAX {
        serves >= SERVES_MAX
    } else {
        serves == option
    }
}

pub fn serves_label(option: u8) -> String {
    if option >= SERVES_MAX {
        format!("{SERVES_MAX}+")
    } else {
        option.to_string()
    }
}

/// The whole catalogue, as the data layer loads it.
#[derive(Clone, Debug, Deserialize)]
pub struct Catalogue {
    pub categories: Vec<Category>,
    pub users: Vec<User>,
    pub recipes: Vec<Recipe>,
}

/// How many recipes the Popular group holds.
pub const POPULAR_COUNT: usize = 8;
/// How many recipes Recently added holds.
pub const RECENT_COUNT: usize = 7;

impl Catalogue {
    pub fn recipe(&self, id: RecipeId) -> &Recipe {
        self.recipes.iter().find(|r| r.id == id).expect("known recipe")
    }

    pub fn user(&self, id: UserId) -> &User {
        self.users.iter().find(|u| u.id == id).expect("known user")
    }

    pub fn category(&self, id: CategoryId) -> &Category {
        self.categories.iter().find(|c| c.id == id).expect("known category")
    }

    /// Categories with how many recipes each holds.
    pub fn categories_with_counts(&self) -> Vec<(&Category, usize)> {
        self.categories.iter().map(|c| (c, self.recipes.iter().filter(|r| r.category == c.id).count())).collect()
    }

    pub fn trending(&self) -> Vec<RecipeId> {
        self.recipes.iter().filter(|r| r.trending).map(|r| r.id).collect()
    }

    pub fn popular(&self) -> Vec<RecipeId> {
        let mut all: Vec<&Recipe> = self.recipes.iter().collect();
        all.sort_by(|a, b| b.popularity.cmp(&a.popularity).then(a.id.cmp(&b.id)));
        all.into_iter().take(POPULAR_COUNT).map(|r| r.id).collect()
    }

    /// The newest recipes, newest first.
    pub fn recent(&self) -> Vec<RecipeId> {
        let mut all: Vec<&Recipe> = self.recipes.iter().collect();
        all.sort_by(|a, b| b.date.cmp(&a.date).then(b.id.cmp(&a.id)));
        all.into_iter().take(RECENT_COUNT).map(|r| r.id).collect()
    }

    /// The recipes a user wrote.
    pub fn by_author(&self, user: UserId) -> Vec<RecipeId> {
        self.recipes.iter().filter(|r| r.author == user).map(|r| r.id).collect()
    }

    /// Cooks ordered by followers, most first.
    pub fn popular_cooks(&self) -> Vec<UserId> {
        let mut all: Vec<&User> = self.users.iter().filter(|u| !self.by_author(u.id).is_empty()).collect();
        all.sort_by(|a, b| b.followers.cmp(&a.followers));
        all.into_iter().map(|u| u.id).collect()
    }

    /// Cooks with a place, nearest first.
    pub fn nearby_cooks(&self) -> Vec<UserId> {
        let mut all: Vec<&User> = self.users.iter().filter(|u| u.place.is_some()).collect();
        all.sort_by(|a, b| a.place.unwrap().km.total_cmp(&b.place.unwrap().km));
        all.into_iter().map(|u| u.id).collect()
    }

    /// The search: the group picks the starting list (all recipes when none), then the text
    /// (in the recipe name or its category name, case ignored) and the other filters narrow it.
    pub fn search(&self, term: &str, filter: &SearchFilter) -> Vec<RecipeId> {
        let start = match filter.group {
            Some(Group::Popular) => self.popular(),
            Some(Group::Trending) => self.trending(),
            Some(Group::Recent) => self.recent(),
            None => self.recipes.iter().map(|r| r.id).collect(),
        };
        let term = term.trim().to_lowercase();
        start
            .into_iter()
            .map(|id| self.recipe(id))
            .filter(|r| {
                term.is_empty()
                    || r.name.to_lowercase().contains(&term)
                    || self.category(r.category).name.to_lowercase().contains(&term)
            })
            .filter(|r| filter.matches(r))
            .map(|r| r.id)
            .collect()
    }
}

/// How many searches are kept; the screen shows the first three.
pub const HISTORY_KEPT: usize = 10;
pub const HISTORY_SHOWN: usize = 3;

/// Records a search term, newest first. While a term is being typed only one entry is kept:
/// when the new text contains the newest entry or is contained in it, it replaces it.
/// Blank text is not recorded, and an older copy of the same term is dropped.
pub fn record_search(history: &mut Vec<String>, term: &str) {
    let term = term.trim();
    if term.is_empty() {
        return;
    }
    let lower = term.to_lowercase();
    if let Some(newest) = history.first() {
        let newest = newest.to_lowercase();
        if lower.contains(&newest) || newest.contains(&lower) {
            history.remove(0);
        }
    }
    history.retain(|h| h.to_lowercase() != lower);
    history.insert(0, term.to_string());
    history.truncate(HISTORY_KEPT);
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct NotificationData {
    pub id: u32,
    pub title: String,
    pub text: String,
    pub hours_ago: i64,
    pub read: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Notification {
    pub id: u32,
    pub title: String,
    pub text: String,
    pub at: NaiveDateTime,
    pub read: bool,
}

impl Notification {
    /// The sample notifications, placed relative to `now`.
    pub fn from_data(data: &NotificationData, now: NaiveDateTime) -> Self {
        Notification {
            id: data.id,
            title: data.title.clone(),
            text: data.text.clone(),
            at: now - Duration::hours(data.hours_ago),
            read: data.read,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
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

    /// By calendar date, so a notification is in exactly one group.
    pub fn of(at: NaiveDateTime, now: NaiveDateTime) -> DayGroup {
        let days = (now.date() - at.date()).num_days();
        match days {
            ..=0 => DayGroup::Today,
            1 => DayGroup::Yesterday,
            _ => DayGroup::Older,
        }
    }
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

/// Notifications that pass `filter`, newest first, in groups Today, Yesterday, Older; empty
/// groups are left out.
pub fn group_notifications(items: &[Notification], filter: ReadFilter, now: NaiveDateTime) -> Vec<(DayGroup, Vec<Notification>)> {
    let mut kept: Vec<&Notification> = items.iter().filter(|n| filter.keeps(n.read)).collect();
    kept.sort_by(|a, b| b.at.cmp(&a.at));
    let mut groups: Vec<(DayGroup, Vec<Notification>)> = Vec::new();
    for n in kept {
        let g = DayGroup::of(n.at, now);
        match groups.last_mut() {
            Some((last, list)) if *last == g => list.push(n.clone()),
            _ => groups.push((g, vec![n.clone()])),
        }
    }
    groups
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cookbook {
    pub id: u32,
    pub name: String,
    pub recipes: Vec<RecipeId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CookbookError {
    NoName,
    NoRecipes,
}

impl CookbookError {
    pub fn message(&self) -> &'static str {
        match self {
            CookbookError::NoName => "Give the cookbook a name.",
            CookbookError::NoRecipes => "Pick at least one recipe for the cookbook.",
        }
    }
}

/// Checks a cookbook before it is saved: a name and at least one recipe.
pub fn validate_cookbook(name: &str, recipes: &[RecipeId]) -> Result<(), CookbookError> {
    if name.trim().is_empty() {
        Err(CookbookError::NoName)
    } else if recipes.is_empty() {
        Err(CookbookError::NoRecipes)
    } else {
        Ok(())
    }
}

/// How many favourites the cookbook editor shows per page.
pub const PAGE_SIZE: usize = 20;

/// Page `page` (from 0) of `items`.
pub fn page<T: Clone>(items: &[T], page: usize) -> Vec<T> {
    items.iter().skip(page * PAGE_SIZE).take(PAGE_SIZE).cloned().collect()
}

pub fn page_count(len: usize) -> usize {
    len.div_ceil(PAGE_SIZE).max(1)
}

/// The vote of the signed-in user on a review.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Vote {
    Like,
    Dislike,
}

/// The vote after the user presses `pressed`: pressing the current vote again takes it back.
pub fn next_vote(current: Option<Vote>, pressed: Vote) -> Option<Vote> {
    if current == Some(pressed) {
        None
    } else {
        Some(pressed)
    }
}

/// Like and dislike counts of a review, the user's vote included.
pub fn vote_counts(review: &Review, mine: Option<Vote>) -> (usize, usize) {
    (
        review.likes.len() + usize::from(mine == Some(Vote::Like)),
        review.dislikes.len() + usize::from(mine == Some(Vote::Dislike)),
    )
}

/// Whether the login form can be sent: both fields non-blank.
pub fn can_sign_in(user: &str, password: &str) -> bool {
    !user.trim().is_empty() && !password.trim().is_empty()
}

/// Whether the registration form can be sent.
pub fn can_register(user: &str, email: &str, password: &str) -> bool {
    can_sign_in(user, password) && email.contains('@') && email.trim().len() >= 3
}

/// Seconds as m:ss.
pub fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn recipe(id: RecipeId, name: &str, category: CategoryId, minutes: u32, difficulty: u8, serves: u8) -> Recipe {
        Recipe {
            id,
            name: name.into(),
            category,
            author: 1,
            minutes,
            difficulty: difficulty.into(),
            serves,
            calories: 100,
            date: NaiveDate::from_ymd_opt(2026, 1, id).unwrap(),
            colors: ["#000".into(), "#111".into(), "#222".into()],
            trending: id % 2 == 0,
            popularity: id * 10,
            ingredients: vec![],
            steps: vec![],
            nutrition: Nutrition { protein: 1.0, carbs: 1.0, fat: 1.0 },
            reviews: vec![],
        }
    }

    fn catalogue() -> Catalogue {
        Catalogue {
            categories: vec![
                Category { id: 1, name: "Breakfast".into(), color: "#fff".into() },
                Category { id: 2, name: "Soups".into(), color: "#fff".into() },
            ],
            users: vec![],
            recipes: vec![
                recipe(1, "Pancakes", 1, 15, 0, 2),
                recipe(2, "Tomato soup", 2, 14, 1, 4),
                recipe(3, "Porridge", 1, 29, 0, 1),
                recipe(4, "Lentil soup", 2, 60, 2, 4),
                recipe(5, "Waffles", 1, 59, 1, 2),
                recipe(6, "Bean soup", 2, 30, 0, 5),
                recipe(7, "Granola", 1, 40, 0, 3),
                recipe(8, "Fish soup", 2, 45, 2, 4),
                recipe(9, "Eggs", 1, 5, 0, 1),
            ],
        }
    }

    #[test]
    fn time_filter_is_strict() {
        let c = catalogue();
        let f = |t| SearchFilter { time: Some(t), ..Default::default() };
        assert_eq!(c.search("", &f(TimeLimit::Under15)), vec![2, 9], "15 is not under 15");
        assert_eq!(c.search("", &f(TimeLimit::Under30)), vec![1, 2, 3, 9], "30 is not under 30");
        assert_eq!(c.search("", &f(TimeLimit::Under60)), vec![1, 2, 3, 5, 6, 7, 8, 9]);
    }

    #[test]
    fn every_set_filter_must_match() {
        let c = catalogue();
        let f = SearchFilter { category: Some(2), difficulty: Some(Difficulty::Advanced), serves: Some(4), ..Default::default() };
        assert_eq!(c.search("", &f), vec![4, 8]);
        let f = SearchFilter { time: Some(TimeLimit::Under60), ..f };
        assert_eq!(c.search("", &f), vec![8]);
        assert_eq!(f.count(), 4);
        let five = SearchFilter { serves: Some(5), ..Default::default() };
        assert_eq!(c.search("", &five), vec![6], "5 means five or more");
        let mut big = recipe(10, "Buns", 1, 90, 1, 12);
        big.trending = false;
        assert!(five.matches(&big));
        assert!(!SearchFilter { serves: Some(4), ..Default::default() }.matches(&big));
    }

    #[test]
    fn group_picks_the_start_and_text_narrows_it() {
        let c = catalogue();
        let trending = SearchFilter { group: Some(Group::Trending), ..Default::default() };
        assert_eq!(c.search("", &trending), vec![2, 4, 6, 8]);
        assert_eq!(c.search("SOUP", &trending), vec![2, 4, 6, 8], "category name matches too");
        assert_eq!(c.search("lentil", &trending), vec![4]);
        let recent = SearchFilter { group: Some(Group::Recent), ..Default::default() };
        assert_eq!(c.search("", &recent), vec![9, 8, 7, 6, 5, 4, 3], "seven newest, newest first");
        let popular = SearchFilter { group: Some(Group::Popular), ..Default::default() };
        assert_eq!(c.search("", &popular).len(), POPULAR_COUNT);
        assert_eq!(c.search("", &popular)[0], 9);
    }

    #[test]
    fn text_matches_name_or_category_ignoring_case() {
        let c = catalogue();
        assert_eq!(c.search("  breakfast ", &SearchFilter::default()), vec![1, 3, 5, 7, 9]);
        assert_eq!(c.search("waf", &SearchFilter::default()), vec![5]);
        assert!(c.search("zzz", &SearchFilter::default()).is_empty());
    }

    #[test]
    fn history_keeps_one_entry_while_typing() {
        let mut h = Vec::new();
        for t in ["p", "pa", "pan", "panc"] {
            record_search(&mut h, t);
        }
        assert_eq!(h, vec!["panc"]);
        record_search(&mut h, "pan");
        assert_eq!(h, vec!["pan"], "deleting letters also replaces");
        record_search(&mut h, "soup");
        assert_eq!(h, vec!["soup", "pan"]);
        record_search(&mut h, "   ");
        assert_eq!(h, vec!["soup", "pan"], "blank is not recorded");
        record_search(&mut h, "rice");
        record_search(&mut h, "Pan");
        assert_eq!(h, vec!["Pan", "rice", "soup"], "an older copy moves to the front");
    }

    #[test]
    fn history_is_bounded() {
        let mut h = Vec::new();
        for i in 0..30 {
            record_search(&mut h, &format!("{}", char::from(b'a' + (i % 26) as u8)).repeat(1 + i / 26));
        }
        assert_eq!(h.len(), HISTORY_KEPT);
    }

    fn at(day: u32, hour: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap().and_hms_opt(hour, 0, 0).unwrap()
    }

    #[test]
    fn notifications_group_by_calendar_date() {
        let now = at(16, 9);
        assert_eq!(DayGroup::of(at(16, 0), now), DayGroup::Today);
        assert_eq!(DayGroup::of(at(15, 23), now), DayGroup::Yesterday, "ten hours ago is yesterday");
        assert_eq!(DayGroup::of(at(15, 1), now), DayGroup::Yesterday, "32 hours ago is still yesterday");
        assert_eq!(DayGroup::of(at(14, 23), now), DayGroup::Older);
    }

    #[test]
    fn notifications_filter_and_group_once() {
        let now = at(16, 9);
        let n = |id, at, read| Notification { id, title: String::new(), text: String::new(), at, read };
        let items = vec![n(1, at(14, 8), true), n(2, at(16, 8), false), n(3, at(15, 2), true), n(4, at(16, 1), true)];
        let all = group_notifications(&items, ReadFilter::All, now);
        let shape: Vec<(DayGroup, Vec<u32>)> = all.iter().map(|(g, l)| (*g, l.iter().map(|n| n.id).collect())).collect();
        assert_eq!(shape, vec![(DayGroup::Today, vec![2, 4]), (DayGroup::Yesterday, vec![3]), (DayGroup::Older, vec![1])]);
        let unread = group_notifications(&items, ReadFilter::Unread, now);
        assert_eq!(unread.len(), 1);
        assert_eq!(unread[0].1[0].id, 2);
        let read = group_notifications(&items, ReadFilter::Read, now);
        assert_eq!(read.iter().map(|(_, l)| l.len()).sum::<usize>(), 3);
    }

    #[test]
    fn cookbook_needs_name_and_recipe() {
        assert_eq!(validate_cookbook("  ", &[1]), Err(CookbookError::NoName));
        assert_eq!(validate_cookbook("Mine", &[]), Err(CookbookError::NoRecipes));
        assert_eq!(validate_cookbook("Mine", &[1]), Ok(()));
    }

    #[test]
    fn paging() {
        let items: Vec<u32> = (0..45).collect();
        assert_eq!(page(&items, 0).len(), 20);
        assert_eq!(page(&items, 2), vec![40, 41, 42, 43, 44]);
        assert_eq!(page_count(45), 3);
        assert_eq!(page_count(0), 1);
    }

    #[test]
    fn votes_toggle_and_count() {
        assert_eq!(next_vote(None, Vote::Like), Some(Vote::Like));
        assert_eq!(next_vote(Some(Vote::Like), Vote::Like), None);
        assert_eq!(next_vote(Some(Vote::Like), Vote::Dislike), Some(Vote::Dislike));
        let r = Review { author: 1, days_ago: 0, text: String::new(), likes: vec![2, 3], dislikes: vec![] };
        assert_eq!(vote_counts(&r, Some(Vote::Like)), (3, 0));
        assert_eq!(vote_counts(&r, Some(Vote::Dislike)), (2, 1));
    }

    #[test]
    fn forms_need_non_blank_fields() {
        assert!(!can_sign_in(" ", "x"));
        assert!(!can_sign_in("a", "  "));
        assert!(can_sign_in("a", "b"));
        assert!(!can_register("a", "nope", "b"));
        assert!(can_register("a", "a@b.c", "b"));
    }

    #[test]
    fn labels() {
        assert_eq!(duration_label(45), "45 min");
        assert_eq!(duration_label(120), "2 h");
        assert_eq!(duration_label(200), "3 h 20 min");
        assert_eq!(clock(65), "1:05");
        assert_eq!(initials("Mara  Okafor"), "MO");
    }
}
