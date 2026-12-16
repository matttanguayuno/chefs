//! The application state: one `Copy` struct of signals, given to every component by context.
//! A favourite, a vote or a cookbook edit is written once here and every screen that reads it
//! follows.

use crate::data;
use crate::model::{self, Catalogue, Cookbook, Notification, RecipeId, SearchFilter, UserId, Vote};
use crate::settings::{self, Settings};
use crate::theme::{Palette, ThemeChoice, DARK, LIGHT};
use chrono::{Local, NaiveDateTime};
use ferroui_view::prelude::*;
use std::collections::HashMap;

/// A full page, kept on the back stack.
#[derive(Clone, Debug, PartialEq)]
pub enum Route {
    Welcome,
    Login,
    Register,
    Main,
    Recipe(RecipeId),
    Cooking(RecipeId),
    Cookbook(u32),
    Map,
}

impl Route {
    /// A key per route, so a page keeps its controls only while it shows the same thing.
    pub fn key(&self) -> String {
        format!("{self:?}")
    }
}

/// The tabs of the main page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tab {
    Home,
    Search,
    Favorites,
}

impl Tab {
    pub const ALL: [Tab; 3] = [Tab::Home, Tab::Search, Tab::Favorites];
    pub fn label(self) -> &'static str {
        match self {
            Tab::Home => "Home",
            Tab::Search => "Search",
            Tab::Favorites => "Favorites",
        }
    }
}

/// What opens over the page as a drawer or sheet.
#[derive(Clone, Debug, PartialEq)]
pub enum Sheet {
    Notifications,
    Filters,
    Profile(UserId),
    Settings,
    /// The cookbook editor: a new cookbook, or the one with this id.
    CookbookEditor(Option<u32>),
}

/// A message that needs an answer before going on.
#[derive(Clone, Debug, PartialEq)]
pub struct Dialog {
    pub title: String,
    pub text: String,
}

/// The signed-in user's own details, edited in Settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Me {
    pub id: UserId,
    pub name: String,
    pub email: String,
    pub phone: String,
}

/// Below this width the main page uses a bottom bar and sheets come up from the bottom.
pub const NARROW: f64 = 720.0;

#[derive(Clone, Copy)]
pub struct Store {
    pub catalogue: &'static Catalogue,
    pub stack: Signal<Vec<Route>>,
    pub tab: Signal<Tab>,
    pub sheet: Signal<Option<Sheet>>,
    pub dialog: Signal<Option<Dialog>>,
    pub toast: Signal<Option<String>>,
    /// Favourite recipes, most recently added first.
    pub favourites: Signal<Vec<RecipeId>>,
    /// The user's vote per review: (recipe, review index).
    pub votes: Signal<HashMap<(RecipeId, usize), Vote>>,
    pub cookbooks: Signal<Vec<Cookbook>>,
    pub me: Signal<Me>,
    pub term: Signal<String>,
    pub filter: Signal<SearchFilter>,
    pub history: Signal<Vec<String>>,
    pub notifications: Signal<Vec<Notification>>,
    pub notify: Signal<bool>,
    pub theme: Signal<ThemeChoice>,
    /// Whether the platform's own theme is dark, for ThemeChoice::System.
    pub system_dark: Signal<bool>,
    pub width: Signal<f64>,
    /// "Now", fixed when the app starts, so groups do not move under the user.
    pub now: NaiveDateTime,
    /// Four random recipes for Search's Recommended, and four from popular cooks; picked
    /// once per run.
    pub recommended: Signal<Vec<RecipeId>>,
    pub from_chefs: Signal<Vec<RecipeId>>,
}

/// A small random generator, so the picks need no extra dependency.
fn picks(catalogue: &Catalogue, mut seed: u64) -> (Vec<RecipeId>, Vec<RecipeId>) {
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut take = |pool: Vec<RecipeId>| {
        let mut pool = pool;
        let mut out = Vec::new();
        while out.len() < 4 && !pool.is_empty() {
            let i = (next() % pool.len() as u64) as usize;
            out.push(pool.remove(i));
        }
        out
    };
    let recommended = take(catalogue.recipes.iter().map(|r| r.id).collect());
    let cooks: Vec<UserId> = catalogue.popular_cooks().into_iter().take(4).collect();
    let chefs = take(catalogue.recipes.iter().filter(|r| cooks.contains(&r.author) && !recommended.contains(&r.id)).map(|r| r.id).collect());
    (recommended, chefs)
}

/// The seed of the picks: `LADLE_SEED` when set (for repeatable screenshots), else the clock.
fn seed() -> u64 {
    std::env::var("LADLE_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or_else(|| {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1)
    }) | 1
}

impl Store {
    /// A store with the sample data and the saved settings, on the Welcome page.
    pub fn new(saved: Settings) -> Store {
        Store::with_now(saved, Local::now().naive_local())
    }

    pub fn with_now(saved: Settings, now: NaiveDateTime) -> Store {
        let catalogue = data::catalogue();
        let me = catalogue.user(data::ME);
        let (recommended, from_chefs) = picks(catalogue, seed());
        Store {
            catalogue,
            stack: signal(vec![Route::Welcome]),
            tab: signal(Tab::Home),
            sheet: signal(None),
            dialog: signal(None),
            toast: signal(None),
            favourites: signal(data::favourites()),
            votes: signal(HashMap::new()),
            cookbooks: signal(data::cookbooks()),
            me: signal(Me { id: me.id, name: me.name.clone(), email: me.email.clone(), phone: me.phone.clone() }),
            term: signal(String::new()),
            filter: signal(SearchFilter::default()),
            history: signal(saved.history),
            notifications: signal(data::notifications(now)),
            notify: signal(saved.notifications),
            theme: signal(saved.theme),
            system_dark: signal(false),
            width: signal(1200.0),
            now,
            recommended: signal(recommended),
            from_chefs: signal(from_chefs),
        }
    }

    pub fn settings(&self) -> Settings {
        Settings { theme: self.theme.get_untracked(), notifications: self.notify.get_untracked(), history: self.history.get_untracked() }
    }

    fn save(&self) {
        settings::save(&self.settings());
    }

    // --- look -----------------------------------------------------------------------------

    pub fn is_dark(&self) -> bool {
        match self.theme.get() {
            ThemeChoice::System => self.system_dark.get(),
            ThemeChoice::Light => false,
            ThemeChoice::Dark => true,
        }
    }

    /// The palette of the current theme. Reading it follows the theme.
    pub fn pal(&self) -> Palette {
        if self.is_dark() {
            DARK
        } else {
            LIGHT
        }
    }

    pub fn narrow(&self) -> bool {
        self.width.get() < NARROW
    }

    pub fn set_theme(&self, choice: ThemeChoice) {
        self.theme.set(choice);
        self.save();
    }

    pub fn set_notify(&self, on: bool) {
        self.notify.set(on);
        self.save();
    }

    // --- navigation ------------------------------------------------------------------------

    pub fn route(&self) -> Route {
        self.stack.with(|s| s.last().cloned().unwrap_or(Route::Main))
    }

    pub fn go(&self, route: Route) {
        batch(|| {
            self.sheet.set(None);
            self.stack.update(|s| s.push(route));
        });
    }

    /// Replaces the whole back stack with one page.
    pub fn reset_to(&self, route: Route) {
        batch(|| {
            self.sheet.set(None);
            self.stack.set(vec![route]);
        });
    }

    /// Replaces the top page.
    pub fn replace(&self, route: Route) {
        self.stack.update(|s| {
            s.pop();
            s.push(route);
        });
    }

    pub fn can_go_back(&self) -> bool {
        self.stack.with(|s| s.len() > 1)
    }

    pub fn back(&self) {
        if self.sheet.get_untracked().is_some() {
            self.sheet.set(None);
        } else if self.can_go_back() {
            self.stack.update(|s| {
                s.pop();
            });
        }
    }

    pub fn open(&self, sheet: Sheet) {
        self.sheet.set(Some(sheet));
    }

    pub fn close_sheet(&self) {
        self.sheet.set(None);
    }

    pub fn show_tab(&self, tab: Tab) {
        batch(|| {
            self.sheet.set(None);
            if self.route() != Route::Main {
                self.stack.set(vec![Route::Main]);
            }
            self.tab.set(tab);
        });
    }

    /// Signs in (mocked): any non-blank name and password.
    pub fn sign_in(&self, name: &str) {
        let name = name.trim().to_string();
        batch(|| {
            if !name.is_empty() && !name.contains('@') {
                self.me.update(|m| {
                    if name.to_lowercase() != "guest" {
                        m.name = title_case(&name);
                    }
                });
            }
            self.tab.set(Tab::Home);
            self.reset_to(Route::Main);
        });
    }

    pub fn register(&self, name: &str, email: &str) {
        batch(|| {
            self.me.update(|m| {
                m.name = title_case(name.trim());
                m.email = email.trim().to_string();
            });
            self.tab.set(Tab::Home);
            self.reset_to(Route::Main);
        });
    }

    pub fn sign_out(&self) {
        self.reset_to(Route::Login);
    }

    /// Opens Search with `filter` and an empty search box.
    pub fn search_with(&self, filter: SearchFilter) {
        batch(|| {
            self.filter.set(filter);
            self.term.set(String::new());
            self.show_tab(Tab::Search);
        });
    }

    // --- search ----------------------------------------------------------------------------

    /// Sets the search text and records it in the history.
    pub fn set_term(&self, term: String) {
        batch(|| {
            self.history.update(|h| model::record_search(h, &term));
            self.term.set(term);
        });
        self.save();
    }

    pub fn results(&self) -> Vec<RecipeId> {
        let term = self.term.get();
        let filter = self.filter.get();
        self.catalogue.search(&term, &filter)
    }

    // --- favourites ------------------------------------------------------------------------

    pub fn is_favourite(&self, id: RecipeId) -> bool {
        self.favourites.with(|f| f.contains(&id))
    }

    /// Adds or removes a favourite. Removing one also takes it out of every cookbook.
    pub fn toggle_favourite(&self, id: RecipeId) {
        let was = self.favourites.with_untracked(|f| f.contains(&id));
        batch(|| {
            if was {
                self.favourites.update(|f| f.retain(|r| *r != id));
                self.cookbooks.update(|books| {
                    for b in books.iter_mut() {
                        b.recipes.retain(|r| *r != id);
                    }
                });
                self.toast.set(Some(format!("Removed {} from favourites", self.catalogue.recipe(id).name)));
            } else {
                self.favourites.update(|f| f.insert(0, id));
                self.toast.set(Some(format!("Saved {} to favourites", self.catalogue.recipe(id).name)));
            }
        });
    }

    // --- reviews ---------------------------------------------------------------------------

    pub fn vote_of(&self, recipe: RecipeId, review: usize) -> Option<Vote> {
        self.votes.with(|v| v.get(&(recipe, review)).copied())
    }

    pub fn vote(&self, recipe: RecipeId, review: usize, pressed: Vote) {
        self.votes.update(|v| match model::next_vote(v.get(&(recipe, review)).copied(), pressed) {
            Some(vote) => {
                v.insert((recipe, review), vote);
            }
            None => {
                v.remove(&(recipe, review));
            }
        });
    }

    // --- cookbooks -------------------------------------------------------------------------

    pub fn cookbook(&self, id: u32) -> Option<Cookbook> {
        self.cookbooks.with(|b| b.iter().find(|c| c.id == id).cloned())
    }

    /// Saves a new or edited cookbook, or explains in a dialog why it cannot. Returns whether
    /// it was saved.
    pub fn save_cookbook(&self, id: Option<u32>, name: &str, recipes: Vec<RecipeId>) -> bool {
        if let Err(e) = model::validate_cookbook(name, &recipes) {
            self.dialog.set(Some(Dialog { title: "Can't save this cookbook".into(), text: e.message().into() }));
            return false;
        }
        let name = name.trim().to_string();
        batch(|| {
            self.cookbooks.update(|books| match id.and_then(|id| books.iter_mut().find(|b| b.id == id)) {
                Some(book) => {
                    book.name = name.clone();
                    book.recipes = recipes.clone();
                }
                None => {
                    let next = books.iter().map(|b| b.id).max().unwrap_or(0) + 1;
                    books.push(Cookbook { id: next, name: name.clone(), recipes: recipes.clone() });
                }
            });
            self.sheet.set(None);
            self.toast.set(Some(format!("Saved cookbook {name}")));
        });
        true
    }

    // --- notifications ---------------------------------------------------------------------

    pub fn unread(&self) -> usize {
        self.notifications.with(|n| n.iter().filter(|n| !n.read).count())
    }

    pub fn mark_read(&self, id: u32) {
        self.notifications.update(|list| {
            if let Some(n) = list.iter_mut().find(|n| n.id == id) {
                n.read = true;
            }
        });
    }

    pub fn mark_all_read(&self) {
        self.notifications.update(|list| list.iter_mut().for_each(|n| n.read = true));
    }

    // --- profile ---------------------------------------------------------------------------

    pub fn user_name(&self, id: UserId) -> String {
        if id == self.me.with_untracked(|m| m.id) {
            self.me.with(|m| m.name.clone())
        } else {
            self.catalogue.user(id).name.clone()
        }
    }
}

fn title_case(text: &str) -> String {
    text.split_whitespace()
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The store of the component tree.
pub fn use_store() -> Store {
    use_context::<Store>().expect("the store is provided at the root")
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn store() -> (Owner, Store) {
        let owner = Owner::new_root();
        let now = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap().and_hms_opt(12, 0, 0).unwrap();
        let s = owner.with(|| Store::with_now(Settings::default(), now));
        (owner, s)
    }

    #[test]
    fn unfavouriting_takes_a_recipe_out_of_cookbooks() {
        let (_o, s) = store();
        let book = s.cookbooks.get_untracked()[0].clone();
        let id = book.recipes[0];
        assert!(s.is_favourite(id));
        s.toggle_favourite(id);
        assert!(!s.is_favourite(id));
        assert!(!s.cookbook(book.id).unwrap().recipes.contains(&id));
        s.toggle_favourite(id);
        assert_eq!(s.favourites.get_untracked()[0], id, "newest favourite first");
    }

    #[test]
    fn an_invalid_cookbook_opens_a_dialog() {
        let (_o, s) = store();
        let before = s.cookbooks.get_untracked().len();
        assert!(!s.save_cookbook(None, " ", vec![1]));
        assert!(s.dialog.get_untracked().is_some());
        s.dialog.set(None);
        assert!(!s.save_cookbook(None, "Soup club", vec![]));
        assert!(s.save_cookbook(None, "Soup club", vec![1]));
        assert_eq!(s.cookbooks.get_untracked().len(), before + 1);
        let id = s.cookbooks.get_untracked().last().unwrap().id;
        assert!(s.save_cookbook(Some(id), "Soups", vec![1, 12]));
        assert_eq!(s.cookbook(id).unwrap().name, "Soups");
        assert_eq!(s.cookbooks.get_untracked().len(), before + 1, "editing does not add");
    }

    #[test]
    fn navigation() {
        let (_o, s) = store();
        s.sign_in("sam taylor");
        assert_eq!(s.stack.get_untracked(), vec![Route::Main]);
        assert_eq!(s.me.get_untracked().name, "Sam Taylor");
        s.go(Route::Recipe(1));
        s.go(Route::Cooking(1));
        s.open(Sheet::Settings);
        s.back();
        assert_eq!(s.sheet.get_untracked(), None, "back closes a sheet first");
        assert_eq!(s.route(), Route::Cooking(1));
        s.reset_to(Route::Main);
        assert!(!s.can_go_back());
        s.search_with(SearchFilter { group: Some(model::Group::Recent), ..Default::default() });
        assert_eq!(s.tab.get_untracked(), Tab::Search);
    }

    #[test]
    fn votes_show_everywhere() {
        let (_o, s) = store();
        s.vote(1, 0, Vote::Like);
        assert_eq!(s.vote_of(1, 0), Some(Vote::Like));
        s.vote(1, 0, Vote::Like);
        assert_eq!(s.vote_of(1, 0), None);
    }

    #[test]
    fn notifications_mark_read() {
        let (_o, s) = store();
        let unread = s.unread();
        assert!(unread > 0);
        let id = s.notifications.get_untracked().iter().find(|n| !n.read).unwrap().id;
        s.mark_read(id);
        assert_eq!(s.unread(), unread - 1);
        s.mark_all_read();
        assert_eq!(s.unread(), 0);
    }
}
