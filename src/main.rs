//! Ladle: a recipe app written with FerroUI.

mod data;
mod fonts;
mod model;
mod shots;

use ferroui_controls::{AppBuilder, Application};
use ferroui_desktop::AppBuilderDesktopExtensions;
use ferroui_themes_fluent::FluentTheme;
use ferroui_view::prelude::*;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    AppBuilder::configure::<Application>()
        .use_platform_detect()
        .configure_fonts(fonts::install)
        .start(
            move |app, _| {
                app.styles().add(FluentTheme::new().as_style());
                let window = mount_window(|| {
                    rsx! {
                        Window { title: "Ladle", width: 420.0, height: 300.0,
                            StackPanel { margin: 24.0, spacing: 8.0,
                                TextBlock { text: "Ladle", font_size: 40.0, font_family: fonts::heading(), font_weight: ferroui_base::media::FontWeight::ExtraBold }
                                TextBlock { text: "Body text in Figtree, 16 px.", font_size: 16.0, font_family: fonts::body() }
                            }
                        }
                    }
                });
                shots::capture_if_asked(&window, "hello");
                app.run_window(window);
            },
            &args,
        );
}
