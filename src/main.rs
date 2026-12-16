//! Ladle: a recipe app written with FerroUI.

mod app;
mod data;
mod fonts;
mod icons;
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
use ferroui_themes_fluent::{ColorPaletteResources, FluentTheme};
use ferroui_view::prelude::*;
use store::Store;
use theme::ThemeChoice;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    AppBuilder::configure::<Application>()
        .use_platform_detect()
        .configure_fonts(fonts::install)
        .start(
            move |app, _| {
                let fluent = FluentTheme::new();
                // Fluent's own controls (text boxes, the switch) take Ladle's pine green.
                for (variant, palette) in [(ThemeVariant::light(), theme::LIGHT), (ThemeVariant::dark(), theme::DARK)] {
                    let resources = fluent.palettes().try_get_value(&variant).unwrap_or_else(|| {
                        let created = ColorPaletteResources::new();
                        fluent.palettes().add(variant.clone(), created.clone());
                        created
                    });
                    resources.set_accent(palette.primary);
                }
                app.styles().add(fluent.as_style());
                let window = mount_window(|| {
                    let store = Store::new(settings::load());
                    shots::prepare(store);
                    provide_context(store);
                    // The Fluent controls (text boxes, switches) follow the chosen theme.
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
                        Window { title: "Ladle", width: 1180.0, height: 820.0, min_width: 360.0, min_height: 560.0,
                            with(|w: &ferroui_base::Ref<ferroui_controls::Window>| w.set_resources(resource_dictionary().control_theme(ui::button_theme()).build())),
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
