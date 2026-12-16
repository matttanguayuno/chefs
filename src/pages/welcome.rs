//! Uno's WelcomePage: a FlipView of three pages (picture, logo, title, description), its
//! previous / next arrows, the pips, Previous and Next, and Skip to the login.

use crate::images;
use crate::store::{use_store, Route};
use crate::theme::alpha;
use crate::ui::{self, button, Type};
use ferroui_base::animation::{PageSlide, SignedDuration, SlideAxis};
use ferroui_base::layout::{HorizontalAlignment, VerticalAlignment};
use ferroui_base::media::{Stretch, TextAlignment};
use ferroui_base::CornerRadius;
use ferroui_view::prelude::*;
use std::rc::Rc;

/// The three pages: picture, title, description (WelcomePage.xaml).
pub const PAGES: [(&str, &str, &str); 3] = [
    (
        "first_splash_screen",
        "Welcome to your App!",
        "Embark on a delightful coding journey as you discover, create, and share awesome script tailored to your app and project preferences.",
    ),
    (
        "second_splash_screen",
        "Explore Thousands of Recipes",
        "Find your next culinary adventure or last minute lunch from our vast collection of diverse and mouth-watering recipes.",
    ),
    (
        "third_splash_screen",
        "Personalize Your Recipe Journey",
        "Create your own recipe collections, cookbooks, follow other foodies, and share your creations with the Chefs community.",
    ),
];

/// A FlipView arrow at the edge of the pages.
fn arrow(pal: crate::theme::Palette, name: &str, back: bool, on: impl Fn() + 'static) -> Element {
    let chevron = path()
        .data(if back { ferroui_view::path!("M4 0L0 3.5L4 7Z") } else { ferroui_view::path!("M0 0L4 3.5L0 7Z") })
        .fill(pal.on_surface_variant)
        .width(4.0)
        .height(7.0)
        .horizontal_alignment(HorizontalAlignment::Center)
        .vertical_alignment(VerticalAlignment::Center);
    button()
        .name(name.to_string())
        .automation_properties_name(if back { "Previous page" } else { "Next page" })
        .content(chevron)
        .background(alpha(pal.on_surface, 26))
        .corner_radius(4.0)
        .width(20.0)
        .height(36.0)
        .horizontal_alignment(if back { HorizontalAlignment::Left } else { HorizontalAlignment::Right })
        .vertical_alignment(VerticalAlignment::Center)
        .margin((4.0, 0.0))
        .on_click(move |_| on())
        .into()
}

#[component(rerender)]
pub fn Welcome() -> Element {
    let store = use_store();
    let pal = store.pal();
    let wide = store.wide();
    let page = use_signal(|| 0usize);
    let reversed = use_signal(|| false);
    let at = page.get();
    let go = move |to: usize| {
        let to = to.min(PAGES.len() - 1);
        if to != page.get_untracked() {
            batch(|| {
                reversed.set(to < page.get_untracked());
                page.set(to);
            });
        }
    };
    let (picture, title, description) = PAGES[at];
    // WelcomeView: the picture (narrow only), then the logo, title and description. The XAML says
    // VerticalContentAlignment="Bottom", but the running original centres them on desktop.
    let view = rsx! {
        StackPanel { spacing: 24.0, key: at.to_string(), vertical_alignment: if wide { VerticalAlignment::Center } else { VerticalAlignment::Top },
            if !wide {
                Image { source: images::welcome(picture), height: 270.0, stretch: Stretch::UniformToFill }
            }
            StackPanel { spacing: 24.0,
                {ui::logo_with_icon(store)}
                {ui::text(title, Type::TitleLarge, pal.on_surface).margin((32.0, 0.0)).horizontal_alignment(HorizontalAlignment::Center)}
                {ui::text(description, Type::TitleMedium, pal.on_surface).margin((32.0, 0.0)).text_alignment(TextAlignment::Center)}
            }
        }
    };
    let slide: Rc<dyn ferroui_base::animation::IPageTransition> =
        Rc::new(PageSlide::with_duration(SignedDuration::from_milliseconds(250.0), SlideAxis::Horizontal));
    let flip = transitioning_content_control()
        .name("Pages")
        .key("Pages")
        .page_transition(Some(slide))
        .is_transition_reversed(reversed.get())
        .clip_to_bounds(true)
        .content(view);
    let previous_arrow = if at > 0 { arrow(pal, "PreviousPage", true, move || go(at - 1)) } else { Element::Empty };
    let next_arrow = if at + 1 < PAGES.len() { arrow(pal, "NextPage", false, move || go(at + 1)) } else { Element::Empty };
    let controls = rsx! {
        StackPanel { spacing: 16.0, margin: (32.0, 0.0, 32.0, 15.0),
            Border { margin: (0.0, 0.0, 0.0, 10.0), {ui::pips(pal, PAGES.len(), at, Some(Rc::new(go)))} }
            Grid { column_definitions: [star(1.0), star(1.0)], column_spacing: 16.0,
                {ui::outlined_button(pal, "Previous", at > 0, move || go(at.saturating_sub(1))).horizontal_alignment(HorizontalAlignment::Stretch)}
                {ui::primary_button(pal, "Next", at + 1 < PAGES.len(), move || go(at + 1))
                    .horizontal_alignment(HorizontalAlignment::Stretch).set(Grid::column_property(), 1)}
            }
            {ui::text_button(pal, "Skip", None, move || store.reset_to(Route::Login)).name("SkipButton").corner_radius(4.0).padding((12.0, 20.0))
                .horizontal_alignment(HorizontalAlignment::Stretch)}
        }
    };
    let column = rsx! {
        Grid { row_definitions: [star(1.0), auto()],
            Grid {
                {flip}
                {previous_arrow}
                {next_arrow}
            }
            Border { Grid.row: 1, {controls} }
        }
    };
    let half = store.width.get() / 2.0;
    if wide {
        rsx! {
            Grid { name: "WelcomePage", background: pal.surface, column_definitions: [star(1.0), star(1.0)],
                Border { corner_radius: CornerRadius::new(0.0, 8.0, 8.0, 0.0), clip_to_bounds: true,
                    // The original fills the width and shows the top of the 2:3 photo; FerroUI's
                    // UniformToFill keeps the centre, so the size is given and the top aligned.
                    Image { source: images::welcome(&format!("wide_{picture}")), stretch: Stretch::UniformToFill,
                        width: half, height: half * 1.5, vertical_alignment: VerticalAlignment::Top, horizontal_alignment: HorizontalAlignment::Center }
                }
                Border { Grid.column: 1, {column} }
            }
        }
    } else {
        rsx! { Border { name: "WelcomePage", background: pal.surface, {column} } }
    }
}
