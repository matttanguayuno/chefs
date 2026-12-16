//! Chefs in a web page: the app's library as the main view of the browser's single-view
//! lifetime, drawn into the page's `out` element. `wwwroot/main.js` loads the module and calls
//! `runMain`; `scripts/build-site.sh` builds the site.

#![cfg_attr(target_os = "emscripten", no_main)]

#[cfg(not(target_os = "emscripten"))]
fn main() {
    eprintln!("chefs-browser is the web page: build it with scripts/build-site.sh");
}

#[cfg(target_os = "emscripten")]
mod page {
    use ferroui_base::{ferro_class, ferro_impl_classes, instantiate, FerroObjectImpl, Ref};
    use ferroui_browser::BrowserAppBuilder;
    use ferroui_controls::{AppBuilder, Application, ApplicationImpl, ApplicationImplExt, NewApplication};
    use ferroui_themes_material::MaterialAppBuilderExtension;
    use ferroui_base::media::FontManagerOptions;
    use std::cell::Cell;
    use std::rc::Rc;
    use wasm_bindgen::prelude::*;

    ferroui_base::ferro_thread_local! {
        static STARTED: Cell<bool> = const { Cell::new(false) };
    }

    #[repr(C)]
    struct ChefsApp {
        base: Application,
    }
    ferro_class!(ChefsApp:Application);
    ferro_impl_classes!(ChefsApp:FerroObjectImpl);

    impl NewApplication for ChefsApp {
        fn new_application() -> Ref<Self> {
            instantiate(Self { base: Application::construct() })
        }
    }

    impl ApplicationImpl for ChefsApp {
        fn initialize(this: &Self) {
            Self::parent_initialize(this);
            this.styles().add(chefs::material_style());
        }

        fn on_framework_initialization_completed(this: &Self) {
            if let Some(lifetime) =
                this.application_lifetime().as_ref().and_then(|lifetime| lifetime.as_single_view_application_lifetime())
            {
                // The page lives as long as the tab: the owner of the view is never disposed.
                // The view is built inside its owner, so the store it provides reaches the pages.
                let owner = ferroui_view::reactive::Owner::new_root();
                let view = owner.with(|| chefs::page_view().mount());
                lifetime.set_main_view(Some(view));
            }
            Self::parent_on_framework_initialization_completed(this);
        }
    }

    /// Starts the app in the page's `out` element, once.
    #[wasm_bindgen(js_name = runMain)]
    pub fn run_main(_href: &str) {
        if STARTED.with(|s| s.replace(true)) {
            return;
        }
        // A page has no system fonts: Roboto, which the app uses everywhere, is the default.
        AppBuilder::configure::<ChefsApp>()
            .with_material_fonts()
            .with(Rc::new(FontManagerOptions {
                default_family_name: Some("fonts:MaterialRoboto#Roboto".into()),
                ..Default::default()
            }))
            .start_browser_app("out", None);
    }
}
