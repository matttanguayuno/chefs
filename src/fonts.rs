//! The embedded fonts: Bricolage Grotesque for headings, Figtree for text (both OFL).

use ferroui_base::media::fonts::EmbeddedFontCollection;
use ferroui_base::media::{FontFamily, FontManager};
use ferroui_base::platform::register_assets;
use ferroui_base::utilities::UriRef;
use std::rc::Rc;

/// Bricolage Grotesque, for headings.
pub fn heading() -> FontFamily {
    FontFamily::parse("fonts:Ladle#Bricolage Grotesque").expect("heading family")
}

/// Figtree, for text.
pub fn body() -> FontFamily {
    FontFamily::parse("fonts:Ladle#Figtree").expect("body family")
}

macro_rules! font {
    ($file:literal) => {
        (concat!("/Assets/", $file), include_bytes!(concat!("../assets/fonts/", $file)) as &'static [u8])
    };
}

pub fn install(manager: &Rc<FontManager>) {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        register_assets(
            "ladle",
            &[
                font!("BricolageGrotesque-SemiBold.ttf"),
                font!("BricolageGrotesque-Bold.ttf"),
                font!("BricolageGrotesque-ExtraBold.ttf"),
                font!("Figtree-Regular.ttf"),
                font!("Figtree-Medium.ttf"),
                font!("Figtree-SemiBold.ttf"),
                font!("Figtree-Bold.ttf"),
            ],
        )
    });
    manager.add_font_collection(Rc::new(EmbeddedFontCollection::new(
        UriRef::parse_absolute("fonts:Ladle").expect("font key"),
        UriRef::parse_absolute("ferres://ladle/Assets").expect("font asset URI"),
    )));
}
