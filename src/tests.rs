//! Scenario tests: the whole app mounted on FerroUI's test application, driven through its
//! controls by name as a user would (typing sets a field's text, a click raises Click).

use crate::app::App;
use crate::model::{vote_counts, Group, SearchFilter};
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
use ferroui_controls::{CheckBox, ToggleSwitch};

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
            // A phone's width; tests that want the wide layout set it.
            store.width.set(400.0);
            provide_context(store);
            (ferroui_view::rsx! { App {} }.into_element().mount(), store)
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
fn welcome_pages_then_skip_to_login() {
    let ui = Ui::on(Route::Welcome);
    assert!(!ui.enabled("Previous"), "Previous is off on the first page");
    assert!(!ui.has("PreviousPage") && ui.has("NextPage"));
    ui.click("Next");
    assert!(ui.enabled("Previous"));
    ui.click("Next");
    assert!(!ui.enabled("Next"), "Next is off on the last page");
    assert!(ui.has("PreviousPage") && !ui.has("NextPage"));
    ui.click("Previous");
    ui.click("Next");
    ui.click("Page1");
    assert!(!ui.enabled("Previous"), "a dot goes to its page");
    ui.click("NextPage");
    assert!(ui.enabled("Previous"));
    ui.click("SkipButton");
    assert_eq!(ui.store.stack.get_untracked(), vec![Route::Login]);
}

#[test]
fn login_needs_a_name_and_a_password() {
    let ui = Ui::on(Route::Login);
    assert!(!ui.enabled("LoginButton"));
    ui.type_text("LoginUsername", "james");
    assert!(!ui.enabled("LoginButton"));
    ui.type_text("LoginPassword", "secret");
    assert_ne!(ui.find::<TextBox>("LoginPassword").password_char(), '\0', "the password is masked");
    assert!(ui.enabled("LoginButton"));
    let _ = ui.find::<CheckBox>("RememberMe");
    ui.click("LoginButton");
    assert_eq!(ui.store.stack.get_untracked(), vec![Route::Main]);
    assert!(ui.has("HomePage"));
}

#[test]
fn apple_google_and_sign_up_sign_in() {
    for (route, button) in [(Route::Login, "SigninwithApple"), (Route::Login, "SigninwithGoogle"), (Route::Register, "SignUp")] {
        let ui = Ui::on(route);
        ui.click(button);
        assert_eq!(ui.store.route(), Route::Main, "{button}");
    }
    let ui = Ui::on(Route::Login);
    ui.click("RegisterNow");
    assert_eq!(ui.store.route(), Route::Register);
    ui.click("LoginNow");
    assert_eq!(ui.store.route(), Route::Login);
}

#[test]
fn a_category_searches_and_clear_filters_resets() {
    let ui = Ui::on(Route::Main);
    ui.click("Category1");
    assert_eq!(ui.store.tab.get_untracked(), Tab::Search);
    assert_eq!(ui.store.filter.get_untracked().category, Some(1));
    assert!(ui.has("SearchPage"));
    assert_eq!(ui.store.results().len(), 7, "Breakfast has 7 recipes");
    ui.click("Clearfilters");
    assert!(!ui.store.filter.get_untracked().has_filter());
    assert!(!ui.has("Clearfilters"));
    assert_eq!(ui.store.results().len(), 33);
    ui.type_text("Search", "salad");
    assert!(ui.store.results().iter().all(|id| {
        let r = ui.store.catalogue.recipe(*id);
        r.name.to_lowercase().contains("salad") || ui.store.catalogue.category(r.category).name.to_lowercase().contains("salad")
    }));
}

#[test]
fn view_all_opens_popular_and_recent() {
    let ui = Ui::on(Route::Main);
    ui.click("Viewall");
    assert_eq!(ui.store.filter.get_untracked().group, Some(Group::Popular));
    assert_eq!(ui.store.results().len(), 10);
}

#[test]
fn filters_apply_only_on_apply() {
    let ui = Ui::on(Route::Main);
    ui.store.show_tab(Tab::Search);
    ui.run();
    ui.click("FiltersButton");
    assert_eq!(ui.store.sheet.get_untracked(), Some(Sheet::Filters));
    ui.click("ChipTrending");
    ui.click("ChipBeginner");
    assert!(!ui.store.filter.get_untracked().has_filter(), "nothing changes before Apply");
    ui.click("Applyfilter");
    assert_eq!(ui.store.sheet.get_untracked(), None);
    let f = ui.store.filter.get_untracked();
    assert_eq!((f.group, f.difficulty), (Some(Group::Trending), Some(crate::model::Difficulty::Beginner)));
    // Every recipe serves 1, so 2 finds nothing, as in Uno.
    ui.store.filter.set(SearchFilter { serves: Some(2), ..Default::default() });
    ui.run();
    assert!(ui.has("Viewpopularrecipes"));
    ui.click("Viewpopularrecipes");
    assert_eq!(ui.store.filter.get_untracked().group, Some(Group::Popular));
}

#[test]
fn recipe_tabs_votes_and_favourite() {
    let ui = Ui::on(Route::Main);
    ui.store.go(Route::Recipe(2));
    ui.run();
    assert!(ui.has("RecipePage"));
    assert!(ui.has("BottomBar"), "the tab bar stays under a recipe");
    ui.click("TabReviews");
    let review = &ui.store.catalogue.recipe(2).reviews[0];
    let me = ui.store.catalogue.current_user;
    let before = vote_counts(review, me, ui.store.vote_of(2, 0));
    ui.click("Like0");
    let after = vote_counts(review, me, ui.store.vote_of(2, 0));
    assert_ne!(before, after);
    ui.click("Like0");
    assert_eq!(vote_counts(review, me, ui.store.vote_of(2, 0)), before, "the same thumb takes the vote back");
    let fav = ui.store.is_favourite(2);
    ui.click("Favorite");
    assert_eq!(ui.store.is_favourite(2), !fav);
    ui.click("TabNutrition");
    ui.click("Back");
    assert_eq!(ui.store.route(), Route::Main);
}

#[test]
fn live_cooking_to_done_then_favorite_goes_home() {
    let ui = Ui::on(Route::Main);
    ui.store.go(Route::Recipe(1));
    ui.run();
    ui.click("StartCooking");
    assert_eq!(ui.store.route(), Route::Cooking(1));
    let steps = ui.store.catalogue.recipe(1).steps.len();
    for _ in 0..steps {
        ui.click("Next");
    }
    assert!(ui.has("CookingDone"));
    ui.click("Star4");
    ui.click("Previous");
    assert!(ui.has("Cooking"));
    ui.click("Next");
    let fav = ui.store.is_favourite(1);
    ui.click("Favorite");
    assert_eq!(ui.store.is_favourite(1), !fav);
    assert_eq!(ui.store.stack.get_untracked(), vec![Route::Main]);
    assert_eq!(ui.store.tab.get_untracked(), Tab::Home);
}

#[test]
fn a_cookbook_needs_a_name_and_a_recipe() {
    let ui = Ui::on(Route::Main);
    ui.store.show_tab(Tab::Favorites);
    ui.run();
    ui.click("TabMyCookbooks");
    let count = ui.store.cookbooks.get_untracked().len();
    ui.click("AddCookbook");
    assert_eq!(ui.store.route(), Route::CookbookEditor(None));
    ui.click("Createcookbook");
    assert!(ui.has("Dialog"));
    ui.click("DialogOk");
    assert!(!ui.has("Dialog"));
    ui.type_text("Cookbookname", "Weeknights");
    let first = ui.store.favourites.get_untracked()[0];
    ui.click(&format!("Pick{first}"));
    ui.click("Createcookbook");
    let books = ui.store.cookbooks.get_untracked();
    assert_eq!(books.len(), count + 1);
    assert_eq!((books[count].name.as_str(), books[count].recipes.clone()), ("Weeknights", vec![first]));
    assert_eq!(ui.store.route(), Route::Main);
}

#[test]
fn editing_a_cookbook_applies_the_change() {
    let ui = Ui::on(Route::Main);
    ui.store.go(Route::Cookbook(1));
    ui.run();
    ui.click("EditCookbook");
    assert_eq!(ui.store.route(), Route::CookbookEditor(Some(1)));
    ui.type_text("Cookbookname", "Mornings");
    ui.click("Applychange");
    assert_eq!(ui.store.cookbook(1).unwrap().name, "Mornings");
    assert_eq!(ui.store.route(), Route::Cookbook(1));
}

#[test]
fn notifications_filter_and_close() {
    let ui = Ui::on(Route::Main);
    ui.click("Notifications");
    assert!(ui.has("NotificationsPage"));
    ui.click("TabUnread");
    ui.click("TabRead");
    ui.click("TabAll");
    ui.store.notifications.set(vec![]);
    ui.run();
    ui.click("CloseEmpty");
    assert_eq!(ui.store.sheet.get_untracked(), None);
}

#[test]
fn profile_settings_and_back_to_profile() {
    let ui = Ui::on(Route::Main);
    ui.click("Profile");
    let me = ui.store.catalogue.current_user;
    assert_eq!(ui.store.sheet.get_untracked(), Some(Sheet::Profile(me)));
    ui.click("Settings");
    assert_eq!(ui.store.sheet.get_untracked(), Some(Sheet::Settings));
    ui.type_text("MobileNumber", "514-555 0199");
    assert_eq!(ui.store.me.get_untracked().phone, "5145550199", "digits only");
    ui.type_text("Name", "Jim Bondi");
    assert_eq!(ui.store.me.get_untracked().name, "Jim Bondi");
    assert!(!ui.store.notify.get_untracked(), "notifications start off");
    let _ = ui.find::<ToggleSwitch>("NotifySwitch");
    ui.click("Back");
    assert_eq!(ui.store.sheet.get_untracked(), Some(Sheet::Profile(me)));
}

#[test]
fn another_cook_has_no_settings() {
    let ui = Ui::on(Route::Main);
    ui.click("Creator2");
    assert_eq!(ui.store.sheet.get_untracked(), Some(Sheet::Profile(2)));
    assert!(!ui.has("Settings"));
}

#[test]
fn near_me_shows_the_callouts() {
    let ui = Ui::on(Route::Main);
    ui.click("Nearme");
    assert_eq!(ui.store.route(), Route::Map);
    assert!(!ui.has("Callout"));
    ui.click("Pin0");
    assert!(ui.has("Callout"));
    ui.click("Pin0");
    assert!(!ui.has("Callout"));
}

#[test]
fn wide_uses_the_rail_and_a_side_drawer() {
    let ui = Ui::on(Route::Main);
    assert!(ui.has("BottomBar"));
    ui.store.width.set(1280.0);
    ui.run();
    assert!(ui.has("Rail") && !ui.has("BottomBar"));
    ui.click("TabFavorites");
    assert!(ui.has("FavoritesPage"));
    ui.store.theme.set(ThemeChoice::Dark);
    ui.run();
    assert!(ui.store.is_dark());
}
