//! The application state: one `Copy` struct of signals, given to every component by context.
//! A favourite, a vote or a cookbook edit is written once here and every screen that reads it
//! follows.

use crate::data;
use crate::model::{self, Catalogue, Cookbook, CookbookId, Notification, RecipeId, SearchFilter, User, UserId, Vote};
use crate::settings::{self, Settings};
use crate::theme::{Palette, ThemeChoice, DARK, LIGHT};
use chrono::{Local, NaiveDateTime};
use ferroui_view::prelude::*;
use std::collections::HashMap;

/// A page on the back stack. Everything after `Main` shows inside the main page, beside its
/// tabs, as Uno's nested routes do.
#[derive(Clone, Debug, PartialEq)]
pub enum Route {
    Welcome,
    Login,
    Register,
    Main,
    Recipe(RecipeId),
    Cooking(RecipeId),
    Cookbook(CookbookId),
    /// Create a cookbook (None) or update one.
    CookbookEditor(Option<CookbookId>),
    Map,
}

impl Route {
    /// A key per route, so a page keeps its controls only while it shows the same thing.
    pub fn key(&self) -> String {
        format!("{self:?}")
    }

    /// Whether the page shows inside the main page.
    pub fn in_main(&self) -> bool {
        !matches!(self, Route::Welcome | Route::Login | Route::Register)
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

/// What opens in Uno's responsive drawer: from the right when wide, full screen when narrow.
#[derive(Clone, Debug, PartialEq)]
pub enum Sheet {
    Notifications,
    Filters,
    Profile(UserId),
    /// Settings opens from the profile, in the same drawer; back returns to the profile.
    Settings,
}

/// Uno's generic dialog: a title, a text and Close.
#[derive(Clone, Debug, PartialEq)]
pub struct Dialog {
    pub title: String,
    pub text: String,
}

/// Uno Toolkit's "Wide" breakpoint: from here the tabs become a rail and layouts go sideways.
pub const WIDE: f64 = 800.0;
/// Past this the drawer takes a third of the window instead of two thirds.
pub const WIDEST: f64 = 1080.0;

#[derive(Clone, Copy)]
pub struct Store {
    pub catalogue: &'static Catalogue,
    pub stack: Signal<Vec<Route>>,
    pub tab: Signal<Tab>,
    pub sheet: Signal<Option<Sheet>>,
    pub dialog: Signal<Option<Dialog>>,
    /// Favourite recipes, in Uno's order; new ones are added at the end.
    pub favourites: Signal<Vec<RecipeId>>,
    /// The user's vote per review: (recipe, review index).
    pub votes: Signal<HashMap<(RecipeId, usize), Vote>>,
    pub cookbooks: Signal<Vec<Cookbook>>,
    /// The signed-in user, as Settings edits it.
    pub me: Signal<User>,
    pub term: Signal<String>,
    pub filter: Signal<SearchFilter>,
    pub notifications: Signal<Vec<Notification>>,
    pub notify: Signal<bool>,
    pub theme: Signal<ThemeChoice>,
    /// Whether the platform's own theme is dark, for ThemeChoice::System.
    pub system_dark: Signal<bool>,
    pub width: Signal<f64>,
    /// "Now", fixed when the app starts, for grouping notifications.
    pub now: NaiveDateTime,
}

impl Store {
    /// A store with the sample data and the saved settings, on the Welcome page.
    pub fn new(saved: Settings) -> Store {
        Store::with_now(saved, Local::now().naive_local())
    }

    pub fn with_now(saved: Settings, now: NaiveDateTime) -> Store {
        let catalogue = data::catalogue();
        let mut votes = HashMap::new();
        for r in &catalogue.recipes {
            for (i, review) in r.reviews.iter().enumerate() {
                if let Some(v) = model::initial_vote(review, catalogue.current_user) {
                    votes.insert((r.id, i), v);
                }
            }
        }
        Store {
            catalogue,
            stack: signal(vec![Route::Welcome]),
            tab: signal(Tab::Home),
            sheet: signal(None),
            dialog: signal(None),
            favourites: signal(data::favourites()),
            votes: signal(votes),
            cookbooks: signal(data::cookbooks()),
            me: signal(catalogue.user(catalogue.current_user).clone()),
            term: signal(String::new()),
            filter: signal(SearchFilter::default()),
            notifications: signal(data::notifications()),
            notify: signal(saved.notifications),
            theme: signal(saved.theme),
            system_dark: signal(false),
            width: signal(1200.0),
            now,
        }
    }

    pub fn settings(&self) -> Settings {
        Settings { theme: self.theme.get_untracked(), notifications: self.notify.get_untracked() }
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

    /// Uno Toolkit's Wide layout.
    pub fn wide(&self) -> bool {
        self.width.get() >= WIDE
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

    pub fn can_go_back(&self) -> bool {
        self.stack.with(|s| s.len() > 1)
    }

    /// Back: Settings returns to the profile, a drawer closes, else the page before.
    pub fn back(&self) {
        match self.sheet.get_untracked() {
            Some(Sheet::Settings) => self.sheet.set(Some(Sheet::Profile(self.catalogue.current_user))),
            Some(_) => self.sheet.set(None),
            None if self.can_go_back() => self.stack.update(|s| {
                s.pop();
            }),
            None => {}
        }
    }

    pub fn open(&self, sheet: Sheet) {
        self.sheet.set(Some(sheet));
    }

    pub fn close_sheet(&self) {
        self.sheet.set(None);
    }

    /// A tab, from the bar or the rail: back to the tab's own page, as Uno's BackNavigation.
    pub fn show_tab(&self, tab: Tab) {
        batch(|| {
            self.sheet.set(None);
            if self.route() != Route::Main {
                self.stack.set(vec![Route::Main]);
            }
            self.tab.set(tab);
        });
    }

    /// Login, Apple, Google and Sign Up all sign in as the sample user (mocked, as in Uno).
    pub fn sign_in(&self) {
        batch(|| {
            self.tab.set(Tab::Home);
            self.reset_to(Route::Main);
        });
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

    pub fn results(&self) -> Vec<RecipeId> {
        let term = self.term.get();
        let filter = self.filter.get();
        self.catalogue.search(&term, &filter)
    }

    // --- favourites ------------------------------------------------------------------------

    pub fn is_favourite(&self, id: RecipeId) -> bool {
        self.favourites.with(|f| f.contains(&id))
    }

    pub fn toggle_favourite(&self, id: RecipeId) {
        self.favourites.update(|f| {
            if f.contains(&id) {
                f.retain(|r| *r != id);
            } else {
                f.push(id);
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

    pub fn cookbook(&self, id: CookbookId) -> Option<Cookbook> {
        self.cookbooks.with(|b| b.iter().find(|c| c.id == id).cloned())
    }

    /// Creates or updates a cookbook and goes back, or shows Uno's error dialog.
    pub fn save_cookbook(&self, id: Option<CookbookId>, name: &str, recipes: Vec<RecipeId>) -> bool {
        if !model::can_save_cookbook(name, &recipes) {
            let (title, text) = model::COOKBOOK_ERROR;
            self.dialog.set(Some(Dialog { title: title.into(), text: text.into() }));
            return false;
        }
        let name = name.to_string();
        let owner = self.catalogue.current_user;
        batch(|| {
            self.cookbooks.update(|books| match id.and_then(|id| books.iter_mut().find(|b| b.id == id)) {
                Some(book) => {
                    book.name = name.clone();
                    book.recipes = recipes.clone();
                }
                None => {
                    let next = books.iter().map(|b| b.id).max().unwrap_or(0) + 1;
                    books.push(Cookbook { id: next, name: name.clone(), owner, recipes: recipes.clone() });
                }
            });
            self.back();
        });
        true
    }

    // --- notifications ---------------------------------------------------------------------

    pub fn unread(&self) -> usize {
        self.notifications.with(|n| n.iter().filter(|n| !n.read).count())
    }

    // --- profile ---------------------------------------------------------------------------

    /// A user as the app shows them: the signed-in user with Settings' edits.
    pub fn user(&self, id: UserId) -> User {
        if id == self.catalogue.current_user {
            self.me.get()
        } else {
            self.catalogue.user(id).clone()
        }
    }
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
    fn a_cookbook_needs_a_name_and_a_recipe() {
        let (_o, s) = store();
        s.reset_to(Route::Main);
        s.go(Route::CookbookEditor(None));
        let before = s.cookbooks.get_untracked().len();
        assert!(!s.save_cookbook(None, " ", vec![1]));
        assert_eq!(s.dialog.get_untracked().unwrap().title, "Error");
        s.dialog.set(None);
        assert!(!s.save_cookbook(None, "Soup club", vec![]));
        assert!(s.save_cookbook(None, "Soup club", vec![1]));
        assert_eq!(s.cookbooks.get_untracked().len(), before + 1);
        assert_eq!(s.route(), Route::Main, "saving goes back");
        let id = s.cookbooks.get_untracked().last().unwrap().id;
        s.go(Route::CookbookEditor(Some(id)));
        assert!(s.save_cookbook(Some(id), "Soups", vec![1, 12]));
        assert_eq!(s.cookbook(id).unwrap().name, "Soups");
        assert_eq!(s.cookbooks.get_untracked().len(), before + 1, "updating does not add");
    }

    #[test]
    fn navigation() {
        let (_o, s) = store();
        s.sign_in();
        assert_eq!(s.stack.get_untracked(), vec![Route::Main]);
        s.go(Route::Recipe(1));
        s.go(Route::Cooking(1));
        s.open(Sheet::Profile(1));
        s.open(Sheet::Settings);
        s.back();
        assert_eq!(s.sheet.get_untracked(), Some(Sheet::Profile(1)), "Settings goes back to the profile");
        s.back();
        assert_eq!(s.sheet.get_untracked(), None);
        assert_eq!(s.route(), Route::Cooking(1));
        s.show_tab(Tab::Favorites);
        assert_eq!(s.stack.get_untracked(), vec![Route::Main]);
        s.search_with(SearchFilter { group: Some(model::Group::Recent), ..Default::default() });
        assert_eq!(s.tab.get_untracked(), Tab::Search);
    }

    #[test]
    fn favourites_toggle() {
        let (_o, s) = store();
        assert!(!s.is_favourite(1), "Avocado Toast is not saved in Uno's data");
        assert!(s.is_favourite(2));
        s.toggle_favourite(1);
        assert_eq!(s.favourites.get_untracked().last(), Some(&1));
        s.toggle_favourite(1);
        assert!(!s.is_favourite(1));
    }

    #[test]
    fn votes_toggle() {
        let (_o, s) = store();
        s.vote(2, 0, Vote::Like);
        assert_eq!(s.vote_of(2, 0), Some(Vote::Like));
        s.vote(2, 0, Vote::Like);
        assert_eq!(s.vote_of(2, 0), None);
    }
}
