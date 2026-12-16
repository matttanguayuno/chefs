//! The pictures of Uno Chefs, embedded (made by tools/convert_assets.py). Each is decoded once.

use ferroui_base::media::IImage;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// The recipe pictures by file stem.
const RECIPE: &[(&str, &[u8])] = &[
        ("air_fryer_french_fries", include_bytes!("../assets/images/recipes/air_fryer_french_fries.jpg")),
        ("american_hotcakes", include_bytes!("../assets/images/recipes/american_hotcakes.jpg")),
        ("avocado_salad", include_bytes!("../assets/images/recipes/avocado_salad.jpg")),
        ("avocado_toast", include_bytes!("../assets/images/recipes/avocado_toast.jpg")),
        ("banana_muffins", include_bytes!("../assets/images/recipes/banana_muffins.jpg")),
        ("chicken_ramen_bowl", include_bytes!("../assets/images/recipes/chicken_ramen_bowl.jpg")),
        ("circle_cake", include_bytes!("../assets/images/recipes/circle_cake.jpg")),
        ("croissants", include_bytes!("../assets/images/recipes/croissants.jpg")),
        ("fluffy_french_toast", include_bytes!("../assets/images/recipes/fluffy_french_toast.jpg")),
        ("fresh_salad_pasta", include_bytes!("../assets/images/recipes/fresh_salad_pasta.jpg")),
        ("fresh_salad_thaid", include_bytes!("../assets/images/recipes/fresh_salad_thaid.jpg")),
        ("grill_chicken", include_bytes!("../assets/images/recipes/grill_chicken.jpg")),
        ("hasselback_potatoes", include_bytes!("../assets/images/recipes/hasselback_potatoes.jpg")),
        ("homemade_lasagna", include_bytes!("../assets/images/recipes/homemade_lasagna.jpg")),
        ("italian_spaghetti_meatballs", include_bytes!("../assets/images/recipes/italian_spaghetti_meatballs.jpg")),
        ("moms_cheesecake", include_bytes!("../assets/images/recipes/moms_cheesecake.jpg")),
        ("pasta_salad_bowl", include_bytes!("../assets/images/recipes/pasta_salad_bowl.jpg")),
        ("pork_dumplings", include_bytes!("../assets/images/recipes/pork_dumplings.jpg")),
        ("pork_stew", include_bytes!("../assets/images/recipes/pork_stew.jpg")),
        ("prawns_provencale", include_bytes!("../assets/images/recipes/prawns_provencale.jpg")),
        ("roast_beef_tenderloin", include_bytes!("../assets/images/recipes/roast_beef_tenderloin.jpg")),
        ("salmon_croquettes", include_bytes!("../assets/images/recipes/salmon_croquettes.jpg")),
        ("salmon_tomato_sauce", include_bytes!("../assets/images/recipes/salmon_tomato_sauce.jpg")),
        ("spicy_salmon_vegetables", include_bytes!("../assets/images/recipes/spicy_salmon_vegetables.jpg")),
        ("stir_fry_chicken_salad", include_bytes!("../assets/images/recipes/stir_fry_chicken_salad.jpg")),
        ("strawberry_cream_pie", include_bytes!("../assets/images/recipes/strawberry_cream_pie.jpg")),
        ("super_duper_oatmeal", include_bytes!("../assets/images/recipes/super_duper_oatmeal.jpg")),
        ("teriyaki_salmon", include_bytes!("../assets/images/recipes/teriyaki_salmon.jpg")),
        ("tomato_garlic_pasta", include_bytes!("../assets/images/recipes/tomato_garlic_pasta.jpg")),
        ("tomato_pasta", include_bytes!("../assets/images/recipes/tomato_pasta.jpg")),
        ("veggie_sandwich", include_bytes!("../assets/images/recipes/veggie_sandwich.jpg")),
        ("walnut_and_nuts", include_bytes!("../assets/images/recipes/walnut_and_nuts.jpg")),
        ("yogurt_parfait", include_bytes!("../assets/images/recipes/yogurt_parfait.jpg")),
];
/// The profile pictures by file stem.
const PROFILE: &[(&str, &[u8])] = &[
        ("irene_strong", include_bytes!("../assets/images/profiles/irene_strong.jpg")),
        ("james_bondi", include_bytes!("../assets/images/profiles/james_bondi.jpg")),
        ("james_wolden", include_bytes!("../assets/images/profiles/james_wolden.jpg")),
        ("julian_wan", include_bytes!("../assets/images/profiles/julian_wan.jpg")),
        ("mathias_huysmans", include_bytes!("../assets/images/profiles/mathias_huysmans.jpg")),
        ("mike_baker", include_bytes!("../assets/images/profiles/mike_baker.jpg")),
        ("niki_samantha", include_bytes!("../assets/images/profiles/niki_samantha.jpg")),
        ("noemi_macavei", include_bytes!("../assets/images/profiles/noemi_macavei.jpg")),
        ("roberta_any", include_bytes!("../assets/images/profiles/roberta_any.jpg")),
        ("sabrina_may", include_bytes!("../assets/images/profiles/sabrina_may.jpg")),
        ("tamara_bellis", include_bytes!("../assets/images/profiles/tamara_bellis.jpg")),
        ("troyan_smith", include_bytes!("../assets/images/profiles/troyan_smith.jpg")),
];
/// The category pictures by file stem.
const CATEGORY: &[(&str, &[u8])] = &[
        ("american", include_bytes!("../assets/images/categories/american.png")),
        ("breakfast", include_bytes!("../assets/images/categories/breakfast.png")),
        ("chinese", include_bytes!("../assets/images/categories/chinese.png")),
        ("dessert", include_bytes!("../assets/images/categories/dessert.png")),
        ("dinner", include_bytes!("../assets/images/categories/dinner.png")),
        ("healthy", include_bytes!("../assets/images/categories/healthy.png")),
        ("indian", include_bytes!("../assets/images/categories/indian.png")),
        ("lunch", include_bytes!("../assets/images/categories/lunch.png")),
        ("mexican", include_bytes!("../assets/images/categories/mexican.png")),
        ("pasta", include_bytes!("../assets/images/categories/pasta.png")),
        ("pizza", include_bytes!("../assets/images/categories/pizza.png")),
        ("poutine", include_bytes!("../assets/images/categories/poutine.png")),
        ("snack", include_bytes!("../assets/images/categories/snack.png")),
        ("sushi", include_bytes!("../assets/images/categories/sushi.png")),
        ("vegan", include_bytes!("../assets/images/categories/vegan.png")),
];
/// The welcome pictures by file stem.
const WELCOME: &[(&str, &[u8])] = &[
        ("first_splash_screen", include_bytes!("../assets/images/welcome/first_splash_screen.jpg")),
        ("second_splash_screen", include_bytes!("../assets/images/welcome/second_splash_screen.jpg")),
        ("third_splash_screen", include_bytes!("../assets/images/welcome/third_splash_screen.jpg")),
        ("wide_first_splash_screen", include_bytes!("../assets/images/welcome/wide_first_splash_screen.jpg")),
        ("wide_second_splash_screen", include_bytes!("../assets/images/welcome/wide_second_splash_screen.jpg")),
        ("wide_third_splash_screen", include_bytes!("../assets/images/welcome/wide_third_splash_screen.jpg")),
];
/// Logos, empty-state pictures and map marks.
const OTHER: &[(&str, &[u8])] = &[
    ("chefsappsignature_dark", include_bytes!("../assets/images/chefsappsignature_dark.png")),
    ("chefsappsignature_light", include_bytes!("../assets/images/chefsappsignature_light.png")),
    ("chefslogo", include_bytes!("../assets/images/chefslogo.png")),
    ("chefslogo_dark", include_bytes!("../assets/images/chefslogo_dark.png")),
    ("empty_box_dark", include_bytes!("../assets/images/empty_box_dark.png")),
    ("empty_box_light", include_bytes!("../assets/images/empty_box_light.png")),
    ("empty_notification_dark", include_bytes!("../assets/images/empty_notification_dark.png")),
    ("empty_notification_light", include_bytes!("../assets/images/empty_notification_light.png")),
    ("empty_recipe_dark", include_bytes!("../assets/images/empty_recipe_dark.png")),
    ("empty_recipe_light", include_bytes!("../assets/images/empty_recipe_light.png")),
    ("location_circle", include_bytes!("../assets/images/location_circle.png")),
    ("location_pin", include_bytes!("../assets/images/location_pin.png")),
    ("success_dark", include_bytes!("../assets/images/success_dark.png")),
    ("success_light", include_bytes!("../assets/images/success_light.png")),
];

thread_local! {
    static CACHE: RefCell<HashMap<(usize, String), Option<Rc<dyn IImage>>>> = RefCell::new(HashMap::new());
}

fn find(table: &'static [(&'static str, &'static [u8])], stem: &str) -> Option<Rc<dyn IImage>> {
    let bytes = table.iter().find(|(name, _)| *name == stem)?.1;
    CACHE.with(|cache| {
        cache
            .borrow_mut()
            .entry((table.as_ptr() as usize, stem.to_string()))
            .or_insert_with(|| {
                ferroui_base::media::imaging::Bitmap::from_stream(&mut &bytes[..]).ok().map(|b| Rc::new(b) as Rc<dyn IImage>)
            })
            .clone()
    })
}

pub fn recipe(stem: &str) -> Option<Rc<dyn IImage>> {
    find(RECIPE, stem)
}

pub fn profile(stem: &str) -> Option<Rc<dyn IImage>> {
    find(PROFILE, stem)
}

pub fn category(stem: &str) -> Option<Rc<dyn IImage>> {
    find(CATEGORY, stem)
}

/// "first_splash_screen" for the narrow picture, "wide_first_splash_screen" for the wide one.
pub fn welcome(stem: &str) -> Option<Rc<dyn IImage>> {
    find(WELCOME, stem)
}

/// A logo or illustration: "chefslogo", "empty_box_light", "location_pin", …
pub fn other(stem: &str) -> Option<Rc<dyn IImage>> {
    find(OTHER, stem)
}

/// The light or dark version of a themed picture.
pub fn themed(stem: &str, dark: bool) -> Option<Rc<dyn IImage>> {
    match stem {
        "chefslogo" => other(if dark { "chefslogo_dark" } else { "chefslogo" }),
        _ => other(&format!("{stem}_{}", if dark { "dark" } else { "light" })),
    }
}

/// Whether a picture of the kind ("recipe", "profile", "category") is embedded, without
/// decoding it (decoding needs a renderer).
#[cfg(test)]
pub fn embedded(kind: &str, stem: &str) -> bool {
    let table = match kind {
        "recipe" => RECIPE,
        "profile" => PROFILE,
        "category" => CATEGORY,
        "welcome" => WELCOME,
        _ => OTHER,
    };
    table.iter().any(|(name, bytes)| *name == stem && !bytes.is_empty())
}
