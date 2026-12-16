//! Chefs: the Uno Platform Chefs sample, rebuilt with FerroUI.

mod app;
mod data;
mod icons;
mod images;
mod model;
mod pages;
mod settings;
mod shots;
mod store;
mod theme;
mod ui;

#[cfg(test)]
mod tests;

use ferroui_base::styling::ThemeVariant;
use ferroui_controls::{AppBuilder, Application};
use ferroui_desktop::AppBuilderDesktopExtensions;
use ferroui_themes_material::{MaterialAppBuilderExtension, MaterialColorRole as R, MaterialColorScheme, MaterialTheme};
use ferroui_view::prelude::*;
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    AppBuilder::configure::<Application>()
        .use_platform_detect()
        .with_material_fonts()
        .start(
            move |app, _| {
                let material = MaterialTheme::new();
                material.set_color_scheme(ThemeVariant::light(), &scheme(MaterialColorScheme::light(), &theme::LIGHT));
                material.set_color_scheme(ThemeVariant::dark(), &scheme(MaterialColorScheme::dark(), &theme::DARK));
                app.styles().add(material.as_style());
                let window = mount_window(|| {
                    let store = Store::new(settings::load());
                    shots::prepare(store);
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
                    rsx! {
                        Window { title: "Chefs", width: 1280.0, height: 820.0, min_width: 360.0, min_height: 560.0,
                            with(|w: &ferroui_base::Ref<ferroui_controls::Window>| {
                                w.set_resources(resource_dictionary().control_theme(ui::button_theme()).build());
                                // Uno's app icon: icon.svg with icon_foreground.svg at half size.
                                let png: &[u8] = include_bytes!("../assets/images/app_icon.png");
                                w.set_icon(ferroui_controls::WindowIcon::from_stream(&mut &png[..]).ok());
                            }),
                            app::App {}
                        }
                    }
                });
                shots::capture_if_asked(&window);
                app.run_window(window);
            },
            &args,
        );
}
