//! Scenario tests: the whole app mounted on FerroUI's test application, driven through its
//! controls by name as a user would (typing sets a field's text, a click raises Click).

use crate::app::app;
use crate::model::Group;
use crate::settings::Settings;
use crate::store::{Route, Sheet, Store, Tab};
use crate::theme::ThemeChoice;
use chrono::NaiveDate;
use ferroui_base::interactivity::RoutedEventArgs;
use ferroui_base::threading::Dispatcher;
use ferroui_base::media::text_formatting::testing::TextTestScope;
use ferroui_base::platform::IPlatformRenderInterface;
use ferroui_base::{FerroLocator, LocatorExtensions, ObjectType, Ref, StyledElement};
use ferroui_controls::testing::{TestServices, UnitTestApplication, UnitTestApplicationScope};
use ferroui_controls::{Button, Control, TextBlock, TextBox};
use ferroui_view::{provide_context, IntoElement, Owner};

struct Ui {
    root: Ref<Control>,
    store: Store,
    owner: Option<Owner>,
    _app: UnitTestApplicationScope,
    _text: TextTestScope,
}

impl Ui {
    /// The app on `route`, signed in unless the route is before sign-in.
    fn on(route: Route) -> Ui {
        // Text and shapes need a render interface; the text test scope brings one.
        let text = TextTestScope::new();
        let render = FerroLocator::current().get_service::<dyn IPlatformRenderInterface>().expect("a render interface");
        let scope = UnitTestApplication::start(TestServices::mock_threading_interface().with_render_interface(render));
        let owner = Owner::new_root();
        let now = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap().and_hms_opt(12, 0, 0).unwrap();
        let (root, store) = owner.with(|| {
            let store = Store::with_now(Settings::default(), now);
            store.stack.set(vec![route]);
            provide_context(store);
            (app().into_element().mount(), store)
        });
        let ui = Ui { root, store, owner: Some(owner), _app: scope, _text: text };
        ui.run();
        ui
    }

    fn run(&self) {
        Dispatcher::ui_thread().run_jobs(None);
    }

    fn try_find<T: ObjectType>(&self, name: &str) -> Option<Ref<T>> {
        fn search(e: &Ref<StyledElement>, name: &str) -> Option<Ref<StyledElement>> {
            if e.name().as_deref() == Some(name) {
                return Some(e.clone());
            }
            e.logical_children().to_vec().iter().find_map(|c| search(c, name))
        }
        let root: Ref<StyledElement> = self.root.clone().upcast();
        search(&root, name).and_then(|f| f.cast::<T>())
    }

    fn find<T: ObjectType>(&self, name: &str) -> Ref<T> {
        self.try_find(name).unwrap_or_else(|| panic!("no {} named `{name}`", std::any::type_name::<T>()))
    }

    fn has(&self, name: &str) -> bool {
        self.try_find::<Control>(name).is_some()
    }

    fn enabled(&self, name: &str) -> bool {
        self.find::<Button>(name).is_effectively_enabled()
    }

    fn click(&self, name: &str) {
        let b = self.find::<Button>(name);
        assert!(b.is_effectively_enabled(), "`{name}` is enabled");
        b.raise_event(&RoutedEventArgs::with_event(Button::click_event()));
        self.run();
    }

    fn type_text(&self, name: &str, text: &str) {
        self.find::<TextBox>(name).set_text(Some(text));
        self.run();
    }

    fn text(&self, name: &str) -> String {
        let c = self.find::<Control>(name);
        if let Some(t) = c.cast::<TextBox>() {
            return t.text().unwrap_or_default();
        }
        c.cast::<TextBlock>().and_then(|t| t.text()).unwrap_or_default()
    }
}

impl Drop for Ui {
    fn drop(&mut self) {
        if let Some(owner) = self.owner.take() {
            owner.dispose();
        }
    }
}

#[test]
fn welcome_pages_then_login() {
    let ui = Ui::on(Route::Welcome);
    assert!(!ui.has("Previous"), "no Previous on the first page");
    ui.click("Next");
    assert!(ui.has("Previous"));
    ui.click("Previous");
    assert!(!ui.has("Previous"));
    ui.click("Next");
    ui.click("Next");
    assert!(!ui.has("Skip"), "no Skip on the last page");
    ui.click("Next");
    assert_eq!(ui.store.stack.get_untracked(), vec![Route::Login]);

    let ui = Ui::on(Route::Welcome);
    ui.click("Skip");
    assert_eq!(ui.store.route(), Route::Login);
}

#[test]
fn sign_in_needs_both_fields() {
    let ui = Ui::on(Route::Login);
    assert!(!ui.enabled("SignIn"));
    ui.type_text("Username", "sam");
    assert!(!ui.enabled("SignIn"));
    ui.type_text("Password", "   ");
    assert!(!ui.enabled("SignIn"), "blank is not enough");
    ui.type_text("Password", "pw");
    ui.click("SignIn");
    assert_eq!(ui.store.stack.get_untracked(), vec![Route::Main]);
    assert!(ui.text("Greeting").starts_with("Sam,"), "greeting uses the name: {}", ui.text("Greeting"));
}

#[test]
fn register_goes_to_main() {
    let ui = Ui::on(Route::Login);
    ui.click("ToRegister");
    assert!(!ui.enabled("CreateAccount"));
    ui.type_text("RegUsername", "alex kim");
    ui.type_text("RegEmail", "alex@example.com");
    ui.type_text("RegPassword", "pw");
    ui.click("CreateAccount");
    assert_eq!(ui.store.stack.get_untracked(), vec![Route::Main]);
    assert_eq!(ui.store.me.get_untracked().name, "Alex Kim");
}

#[test]
fn a_favourite_shows_everywhere() {
    let ui = Ui::on(Route::Main);
    let id = 4; // Roasted Tomato Soup: not a favourite in the sample data.
    assert!(!ui.store.is_favourite(id));
    ui.click(&format!("Card{id}"));
    assert_eq!(ui.store.route(), Route::Recipe(id));
    ui.click("Favourite");
    assert!(ui.store.is_favourite(id));
    ui.click("Back");
    ui.click("TabFavorites");
    assert!(ui.has(&format!("Card{id}")), "the favourites list shows it");
    assert!(ui.text("Toast").is_empty() || ui.has("Toast"));
}

#[test]
fn view_all_and_categories_open_search_filtered() {
    let ui = Ui::on(Route::Main);
    ui.click("Category2");
    assert_eq!(ui.store.tab.get_untracked(), Tab::Search);
    assert_eq!(ui.store.filter.get_untracked().category, Some(2));
    assert_eq!(ui.text("ResultCount"), "3 recipes");
    ui.click("ClearFilters");
    assert!(ui.store.filter.get_untracked().is_empty());
    assert!(ui.has("Recommended"), "no search: the picks show");
}

#[test]
fn typing_searches_and_records_history() {
    let ui = Ui::on(Route::Main);
    ui.click("TabSearch");
    for t in ["s", "so", "sou", "soup"] {
        ui.type_text("SearchBox", t);
    }
    assert_eq!(ui.text("ResultCount"), "3 recipes");
    assert_eq!(ui.store.history.get_untracked(), vec!["soup"], "one entry while typing");
    ui.type_text("SearchBox", "zzz");
    assert_eq!(ui.text("ResultCount"), "0 recipes");
    ui.type_text("SearchBox", "");
    assert!(ui.has("History0"));
    ui.click("History1");
    assert_eq!(ui.text("SearchBox"), "soup", "a past search fills the box");
}

#[test]
fn filters_apply_and_reset() {
    let ui = Ui::on(Route::Main);
    ui.click("TabSearch");
    ui.click("OpenFilters");
    assert_eq!(ui.store.sheet.get_untracked(), Some(Sheet::Filters));
    ui.click("ChipTrending");
    ui.click("ChipUnder30min");
    ui.click("ChipUnder30min");
    ui.click("ChipUnder60min");
    assert!(ui.store.filter.get_untracked().is_empty(), "nothing applies before Apply");
    ui.click("ApplyFilters");
    let f = ui.store.filter.get_untracked();
    assert_eq!(f.group, Some(Group::Trending));
    assert_eq!(f.time.map(|t| t.minutes()), Some(60), "pressing a chip again clears it; the last choice stays");
    assert_eq!(ui.store.sheet.get_untracked(), None);
    let expected = ui.store.catalogue.search("", &f).len();
    assert_eq!(ui.text("ResultCount"), format!("{expected} recipes"));
    ui.click("OpenFilters");
    ui.click("ResetFilters");
    ui.click("ApplyFilters");
    assert!(ui.store.filter.get_untracked().is_empty());
}

#[test]
fn reviews_vote_and_take_back() {
    let ui = Ui::on(Route::Recipe(11));
    ui.click("TabReviews");
    let before = ui.store.catalogue.recipe(11).reviews[0].likes.len();
    ui.click("Like0");
    assert_eq!(ui.store.vote_of(11, 0), Some(crate::model::Vote::Like));
    ui.click("Dislike0");
    assert_eq!(ui.store.vote_of(11, 0), Some(crate::model::Vote::Dislike));
    ui.click("Dislike0");
    assert_eq!(ui.store.vote_of(11, 0), None);
    assert_eq!(ui.store.catalogue.recipe(11).reviews[0].likes.len(), before);
}

#[test]
fn cooking_ends_home_with_a_clear_stack() {
    let ui = Ui::on(Route::Main);
    ui.store.go(Route::Recipe(4));
    ui.run();
    ui.click("StartCooking");
    assert!(!ui.enabled("StepBack"), "no Back on the first step");
    ui.click("StepNext");
    ui.click("StepBack");
    ui.click("StepNext");
    ui.click("StepNext");
    ui.click("StepNext");
    assert!(ui.has("Completed"));
    ui.click("Previous");
    assert!(!ui.has("Completed"));
    ui.click("StepNext");
    ui.click("FavoriteDone");
    assert_eq!(ui.store.stack.get_untracked(), vec![Route::Main]);
    assert_eq!(ui.store.tab.get_untracked(), Tab::Home);
    assert!(ui.store.is_favourite(4));
}

#[test]
fn each_step_has_its_own_timer() {
    let ui = Ui::on(Route::Cooking(1));
    let minutes: Vec<u32> = ui.store.catalogue.recipe(1).steps.iter().map(|s| s.minutes).collect();
    assert_eq!(ui.text("TimerText"), crate::model::clock(minutes[0] * 60));
    ui.click("TimerToggle");
    ui.click("ResetTimer");
    assert_eq!(ui.text("TimerText"), crate::model::clock(minutes[0] * 60));
    ui.click("StepNext");
    assert_eq!(ui.text("TimerText"), crate::model::clock(minutes[1] * 60), "the next step loads its own time");
    assert_eq!(ui.text("StepTitle"), ui.store.catalogue.recipe(1).steps[1].title);
}

#[test]
fn a_cookbook_needs_a_name_and_a_recipe() {
    let ui = Ui::on(Route::Main);
    ui.click("TabFavorites");
    ui.click("TabMyCookbooks");
    ui.click("NewCookbook");
    ui.click("SaveCookbook");
    assert!(ui.has("Dialog"));
    ui.click("DialogOk");
    assert!(!ui.has("Dialog"));
    ui.type_text("CookbookName", "Soups");
    ui.click("SaveCookbook");
    assert!(ui.has("Dialog"), "a name alone is not enough");
    ui.click("DialogOk");
    ui.click("Pick12");
    ui.click("Pick16");
    ui.click("Pick16");
    ui.click("SaveCookbook");
    assert!(!ui.has("Dialog"));
    let books = ui.store.cookbooks.get_untracked();
    let book = books.last().unwrap();
    assert_eq!((book.name.as_str(), book.recipes.clone()), ("Soups", vec![12]));
    assert_eq!(ui.store.sheet.get_untracked(), None);
}

#[test]
fn editing_a_cookbook_keeps_its_id() {
    let ui = Ui::on(Route::Main);
    ui.store.go(Route::Cookbook(1));
    ui.run();
    ui.click("EditCookbook");
    assert_eq!(ui.text("CookbookName"), "Weeknights");
    ui.type_text("CookbookName", "School nights");
    ui.click("SaveCookbook");
    assert_eq!(ui.store.cookbook(1).unwrap().name, "School nights");
}

#[test]
fn notifications_read_and_badge() {
    let ui = Ui::on(Route::Main);
    assert_eq!(ui.text_in_badge(), "3");
    ui.click("Bell");
    assert!(ui.has("GroupToday") && ui.has("GroupYesterday") && ui.has("GroupOlder"));
    ui.click("Notification1");
    assert_eq!(ui.store.unread(), 2);
    ui.click("TabUnread");
    assert!(!ui.has("Notification1"));
    ui.click("MarkAllRead");
    assert_eq!(ui.store.unread(), 0);
    assert!(!ui.has("UnreadBadge"));
}

impl Ui {
    fn text_in_badge(&self) -> String {
        let badge = self.find::<ferroui_controls::Border>("UnreadBadge");
        badge.child().and_then(|c| c.cast::<TextBlock>()).and_then(|t| t.text()).unwrap_or_default()
    }
}

#[test]
fn settings_change_theme_and_details() {
    let ui = Ui::on(Route::Main);
    ui.click("MeButton");
    ui.click("OpenSettings");
    ui.click("ChipDark");
    assert_eq!(ui.store.theme.get_untracked(), ThemeChoice::Dark);
    assert!(ui.store.pal().dark);
    ui.type_text("SettingsName", "Robin Q");
    assert_eq!(ui.store.me.get_untracked().name, "Robin Q");
    ui.click("SignOut");
    assert_eq!(ui.store.stack.get_untracked(), vec![Route::Login]);
}

#[test]
fn narrow_uses_a_bottom_bar_and_wide_a_rail() {
    let ui = Ui::on(Route::Main);
    ui.store.width.set(1200.0);
    ui.run();
    assert!(ui.has("Rail") && !ui.has("BottomBar"));
    ui.store.width.set(400.0);
    ui.run();
    assert!(ui.has("BottomBar") && !ui.has("Rail"));
}

#[test]
fn back_closes_the_sheet_first() {
    let ui = Ui::on(Route::Main);
    ui.store.go(Route::Map);
    ui.run();
    ui.store.open(Sheet::Profile(4));
    ui.run();
    assert!(ui.has("Sheet"));
    ui.click("CloseSheet");
    assert!(!ui.has("Sheet"));
    ui.click("Back");
    assert_eq!(ui.store.route(), Route::Main);
}
