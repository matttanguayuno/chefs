//! The desktop app: Chefs in a window.

use chefs::{app, material_style, shots, start_store, ui};
use ferroui_controls::{AppBuilder, Application};
use ferroui_desktop::AppBuilderDesktopExtensions;
use ferroui_themes_material::MaterialAppBuilderExtension;
use ferroui_view::prelude::*;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let builder = AppBuilder::configure::<Application>().use_platform_detect().with_material_fonts();
    // On Linux the cooking video hands its frames over through EGL (FerroUI's PortableMedia
    // sample does the same); GLX and software drawing stay as the fallbacks.
    #[cfg(target_os = "linux")]
    let builder = builder.with(std::rc::Rc::new(ferroui_x11::X11PlatformOptions {
        rendering_mode: vec![ferroui_x11::X11RenderingMode::Egl, ferroui_x11::X11RenderingMode::Glx, ferroui_x11::X11RenderingMode::Software],
        gl_profiles: vec![ferroui_opengl::GlVersion::new(ferroui_opengl::GlProfileType::OpenGLES, 3, 0)],
        ..Default::default()
    }));
    builder
        .start(
            move |app, _| {
                app.styles().add(material_style());
                let window = mount_window(|| {
                    let store = start_store();
                    shots::prepare(store);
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
