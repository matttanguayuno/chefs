//! Chefs: the Uno Platform Chefs sample, rebuilt with FerroUI. The library is the whole app;
//! `src/main.rs` runs it in a desktop window and `chefs-browser` in a web page.

pub mod app;
mod data;
mod icons;
mod images;
mod model;
mod pages;
pub mod settings;
#[cfg(feature = "desktop")]
pub mod shots;
pub mod store;
pub mod theme;
mod tiles;
pub mod ui;
mod video;

#[cfg(test)]
mod tests;

use ferroui_base::styling::{IStyle, ThemeVariant};
use ferroui_controls::Application;
use ferroui_themes_material::{MaterialColorRole as R, MaterialColorScheme, MaterialTheme};
use ferroui_view::prelude::*;
use std::rc::Rc;
use store::Store;
use theme::{Palette, ThemeChoice};

/// Material's colour scheme with Uno Chefs' colours (ColorPaletteOverride.xaml).
pub fn scheme(base: MaterialColorScheme, p: &Palette) -> MaterialColorScheme {
    base.with_color(R::Primary, p.primary)
        .with_color(R::OnPrimary, p.on_primary)
        .with_color(R::Background, p.background)
        .with_color(R::OnBackground, p.on_background)
        .with_color(R::Surface, p.surface)
        .with_color(R::OnSurface, p.on_surface)
        .with_color(R::OnSurfaceVariant, p.on_surface_variant)
        .with_color(R::SurfaceVariant, p.surface_variant)
        .with_color(R::InverseSurface, p.surface_inverse)
        .with_color(R::InverseOnSurface, p.on_surface_inverse)
        .with_color(R::SecondaryContainer, p.secondary_container)
        .with_color(R::OnSecondaryContainer, p.on_secondary_container)
        .with_color(R::Outline, p.outline)
        .with_color(R::OutlineVariant, p.outline_variant)
}

/// The Material theme in Chefs' colours, light and dark.
pub fn material_style() -> Rc<dyn IStyle> {
    // The chart controls of the Nutrition tab; also registers their engine's types.
    ferroui_controls_livecharts::register_types();
    // The cooking video's player, and the WinUI theme of its controls.
    ferroui_media_video_controls::register_types();
    ferroui_themes_winui::register_types();
    let material = MaterialTheme::new();
    material.set_color_scheme(ThemeVariant::light(), &scheme(MaterialColorScheme::light(), &theme::LIGHT));
    material.set_color_scheme(ThemeVariant::dark(), &scheme(MaterialColorScheme::dark(), &theme::DARK));
    material.as_style()
}

/// Makes the app's store, shares it with the pages, and keeps the Material controls on the
/// chosen theme. Call inside the owner of the view.
pub fn start_store() -> Store {
    let store = Store::new(settings::load());
    provide_context(store);
    // The Material controls (text boxes, the switch, the combo box) follow the chosen theme.
    effect(move || {
        let variant = match store.theme.get() {
            ThemeChoice::System => None,
            ThemeChoice::Light => Some(ThemeVariant::light()),
            ThemeChoice::Dark => Some(ThemeVariant::dark()),
        };
        if let Some(app) = Application::current() {
            app.set_requested_theme_variant(variant);
        }
    });
    store
}

/// The whole app as one view, for a host without a window (the web page): the button theme
/// the window carries on the desktop is set on the root here.
pub fn page_view() -> Element {
    start_store();
    rsx! {
        Border {
            with(|b: &ferroui_base::Ref<ferroui_controls::Border>| {
                b.set_resources(resource_dictionary().control_theme(ui::button_theme()).build());
            }),
            app::App {}
        }
    }
}
