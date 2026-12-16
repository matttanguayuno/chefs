//! Screenshots. With `CHEFS_SHOTS=<dir>` the app walks through every scene at a narrow and a
//! wide size, in light and dark, writes `<dir>/<scene>-<size>-<theme>.png` for each, and closes.
//! `CHEFS_SCENES=home,recipe` limits the scenes; `CHEFS_SIZES=narrow` and `CHEFS_THEMES=dark`
//! limit the rest.

use crate::model::{Group, SearchFilter};
use crate::store::{Route, Sheet, Store, Tab};
use crate::theme::ThemeChoice;
use ferroui_base::interactivity::RoutedEventArgs;
use ferroui_base::media::imaging::{IBitmap, PngBitmapEncoderOptions, RenderTargetBitmap};
use ferroui_base::threading::{DispatcherPriority, DispatcherTimer};
use ferroui_base::{PixelSize, Ref, StyledElement, Vector, Visual};
use ferroui_controls::{Button, Window};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

const SHOTS: &str = "CHEFS_SHOTS";

thread_local! {
    static STORE: RefCell<Option<Store>> = const { RefCell::new(None) };
}

/// Keeps the store for the screenshot run.
pub fn prepare(store: Store) {
    if std::env::var_os(SHOTS).is_some() {
        STORE.with(|s| *s.borrow_mut() = Some(store));
    }
}

type Step = Box<dyn Fn(Store, &Ref<Window>)>;

fn go(route: Route) -> Step {
    Box::new(move |s, _| s.reset_to(route.clone()))
}

fn main_tab(tab: Tab) -> Step {
    Box::new(move |s, _| {
        s.reset_to(Route::Main);
        s.tab.set(tab);
    })
}

/// Clicks the button named `name`, as a user would.
fn click(name: &'static str) -> Step {
    Box::new(move |_, w| match find(w, name) {
        Some(b) => b.raise_event(&RoutedEventArgs::with_event(Button::click_event())),
        None => eprintln!("shots: no button named {name}"),
    })
}

fn find(window: &Ref<Window>, name: &str) -> Option<Ref<Button>> {
    fn search(e: &Ref<StyledElement>, name: &str) -> Option<Ref<StyledElement>> {
        if e.name().as_deref() == Some(name) {
            return Some(e.clone());
        }
        e.logical_children().to_vec().iter().find_map(|c| search(c, name))
    }
    let root: Ref<StyledElement> = window.clone().upcast();
    search(&root, name).and_then(|f| f.cast::<Button>())
}

/// The scenes: each is a list of steps, run one per frame, then the picture.
fn scenes() -> Vec<(&'static str, Vec<Step>)> {
    vec![
        ("01-welcome", vec![go(Route::Welcome)]),
        ("02-welcome-second", vec![go(Route::Welcome), click("Next")]),
        ("02-welcome-last", vec![go(Route::Welcome), click("Next"), click("Next")]),
        ("02-welcome-back", vec![go(Route::Welcome), click("Next"), click("Next"), click("Previous")]),
        ("03-login", vec![go(Route::Login)]),
        ("04-register", vec![go(Route::Login), Box::new(|s, _| s.go(Route::Register))]),
        ("05-home", vec![main_tab(Tab::Home)]),
        ("06-search", vec![main_tab(Tab::Search), Box::new(|s, _| { s.term.set(String::new()); s.filter.set(SearchFilter::default()); })]),
        ("07-search-filtered", vec![main_tab(Tab::Search), Box::new(|s, _| s.search_with(SearchFilter { group: Some(Group::Popular), ..Default::default() }))]),
        ("08-search-empty", vec![main_tab(Tab::Search), Box::new(|s, _| { s.filter.set(SearchFilter::default()); s.term.set("zzz".into()); })]),
        ("09-filters", vec![main_tab(Tab::Search), Box::new(|s, _| { s.term.set(String::new()); s.filter.set(SearchFilter { group: Some(Group::Trending), serves: Some(1), ..Default::default() }); s.open(Sheet::Filters); })]),
        ("10-recipe", vec![main_tab(Tab::Home), Box::new(|s, _| s.go(Route::Recipe(1)))]),
        ("11-recipe-steps", vec![main_tab(Tab::Home), Box::new(|s, _| s.go(Route::Recipe(1))), click("TabSteps")]),
        ("12-recipe-reviews", vec![main_tab(Tab::Home), Box::new(|s, _| s.go(Route::Recipe(2))), click("TabReviews"), click("Like0")]),
        ("13-recipe-nutrition", vec![main_tab(Tab::Home), Box::new(|s, _| s.go(Route::Recipe(1))), click("TabNutrition")]),
        ("14-cooking", vec![main_tab(Tab::Home), Box::new(|s, _| { s.go(Route::Recipe(1)); s.go(Route::Cooking(1)); })]),
        ("15-cooking-done", vec![main_tab(Tab::Home), Box::new(|s, _| { s.go(Route::Recipe(1)); s.go(Route::Cooking(1)); }), click("Next"), click("Next"), click("Next")]),
        ("16-favorites", vec![main_tab(Tab::Favorites)]),
        ("17-cookbooks", vec![main_tab(Tab::Favorites), click("TabMyCookbooks")]),
        ("18-cookbook", vec![main_tab(Tab::Favorites), Box::new(|s, _| s.go(Route::Cookbook(1)))]),
        ("19-cookbook-editor", vec![main_tab(Tab::Favorites), Box::new(|s, _| { s.go(Route::Cookbook(1)); s.go(Route::CookbookEditor(Some(1))); })]),
        ("20-cookbook-error", vec![main_tab(Tab::Favorites), Box::new(|s, _| s.go(Route::CookbookEditor(None))), click("Createcookbook")]),
        ("21-notifications", vec![main_tab(Tab::Home), Box::new(|s, _| s.open(Sheet::Notifications))]),
        ("22-profile", vec![main_tab(Tab::Home), Box::new(|s, _| s.open(Sheet::Profile(1)))]),
        ("23-profile-other", vec![main_tab(Tab::Home), Box::new(|s, _| s.open(Sheet::Profile(2)))]),
        ("24-settings", vec![main_tab(Tab::Home), Box::new(|s, _| s.open(Sheet::Settings))]),
        ("25-map", vec![main_tab(Tab::Home), Box::new(|s, _| s.go(Route::Map))]),
    ]
}

fn wanted(var: &str, all: &[&'static str]) -> Vec<&'static str> {
    match std::env::var(var) {
        Ok(v) if !v.is_empty() => all.iter().copied().filter(|a| v.split(',').any(|w| a.contains(w.trim()))).collect(),
        _ => all.to_vec(),
    }
}

/// Starts the screenshot run when `CHEFS_SHOTS` names a directory.
pub fn capture_if_asked(window: &Ref<Window>) {
    let Some(dir) = std::env::var_os(SHOTS).map(PathBuf::from) else { return };
    let Some(store) = STORE.with(|s| *s.borrow()) else { return };
    let _ = std::fs::create_dir_all(&dir);
    // "uno" is the size the original was compared at; it runs only when asked for.
    let sizes: Vec<(&str, f64, f64)> = match std::env::var("CHEFS_SIZES") {
        Ok(v) if v.contains("uno") => wanted("CHEFS_SIZES", &["narrow", "wide", "uno"]),
        _ => wanted("CHEFS_SIZES", &["narrow", "wide"]),
    }
    .into_iter()
    .map(|s| match s {
        "narrow" => (s, 400.0, 860.0),
        "uno" => (s, 2560.0, 1372.0),
        _ => (s, 1280.0, 820.0),
    })
    .collect();
    let themes = wanted("CHEFS_THEMES", &["light", "dark"]);
    let all = scenes();
    let names: Vec<&'static str> = all.iter().map(|(n, _)| *n).collect();
    let picked = wanted("CHEFS_SCENES", &names);
    let scenes: Rc<Vec<(&'static str, Vec<Step>)>> = Rc::new(all.into_iter().filter(|(n, _)| picked.contains(n)).collect());

    // Every (size, theme, scene), and per job its steps then the picture.
    let mut jobs = Vec::new();
    for (size, w, h) in &sizes {
        for theme in &themes {
            for i in 0..scenes.len() {
                jobs.push((*size, *w, *h, *theme, i));
            }
        }
    }
    let jobs = Rc::new(jobs);
    let job = Rc::new(Cell::new(0usize));
    let phase = Rc::new(Cell::new(0usize));
    let window = window.clone();
    let delay = std::env::var("CHEFS_SHOTS_DELAY_MS").ok().and_then(|m| m.parse().ok()).unwrap_or(350);
    DispatcherTimer::run(
        move || {
            let Some(&(size, w, h, theme, i)) = jobs.get(job.get()) else {
                window.close();
                return false;
            };
            let (name, steps) = &scenes[i];
            let p = phase.get();
            if p == 0 {
                window.set_width(w);
                window.set_height(h);
                store.theme.set(if theme == "dark" { ThemeChoice::Dark } else { ThemeChoice::Light });
                store.dialog.set(None);
                store.sheet.set(None);
            } else if p <= steps.len() {
                steps[p - 1](store, &window);
            } else if p >= steps.len() + 3 {
                capture(&window, &dir.join(format!("{name}-{size}-{theme}.png")));
                job.set(job.get() + 1);
                phase.set(0);
                return true;
            }
            phase.set(p + 1);
            true
        },
        Duration::from_millis(delay),
        DispatcherPriority::NORMAL,
    )
    .detach();
}

fn capture(window: &Ref<Window>, file: &Path) {
    let scaling = window.render_scaling();
    let size = window.client_size();
    let pixels = PixelSize::new((size.width * scaling).round() as i32, (size.height * scaling).round() as i32);
    let bitmap = RenderTargetBitmap::with_dpi(pixels, Vector::new(96.0 * scaling, 96.0 * scaling));
    let visual: Ref<Visual> = window.clone().upcast();
    bitmap.render(&visual);
    let mut out = Vec::new();
    match IBitmap::save(&*bitmap, &mut out, &PngBitmapEncoderOptions::default().into()).and_then(|()| std::fs::write(file, out)) {
        Ok(()) => println!("wrote {}", file.display()),
        Err(error) => eprintln!("could not write {}: {error}", file.display()),
    }
}
