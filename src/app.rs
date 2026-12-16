//! The root: the page on top of the back stack, and above it Uno's responsive drawer and the
//! dialog. Records the window width so pages switch between the narrow and wide layouts.

use crate::pages;
use crate::store::{use_store, Route, Sheet, WIDE, WIDEST};
use crate::theme::ThemeChoice;
use crate::ui::{self, Type};
use ferroui_base::layout::{HorizontalAlignment, VerticalAlignment};
use ferroui_base::styling::ThemeVariant;
use ferroui_base::{CornerRadius, Visual};
use ferroui_view::prelude::*;

#[component(rerender)]
pub fn App() -> Element {
    let store = use_store();
    // With the System theme, the platform's variant decides the palette too.
    let variant = use_theme_variant();
    use_effect_with((variant, store.theme.get()), move |(variant, choice)| {
        if *choice == ThemeChoice::System {
            let dark = variant.as_ref() == Some(&ThemeVariant::dark());
            if store.system_dark.get_untracked() != dark {
                store.system_dark.set(dark);
            }
        }
    });
    let pal = store.pal();
    let route = store.route();
    let page = match route {
        Route::Welcome => rsx! { pages::welcome::Welcome {} },
        Route::Login => rsx! { pages::login::Login {} },
        Route::Register => rsx! { pages::login::Register {} },
        _ => rsx! { pages::main::MainPage {} },
    };
    let key = if route.in_main() { "Main".to_string() } else { route.key() };
    rsx! {
        Grid { name: "Root", background: pal.background,
            on_changed(Visual::bounds_property(), move |rect| {
                let w = rect.width;
                if (store.width.get_untracked() - w).abs() > 0.5 {
                    store.width.set(w);
                }
            }),
            Border { key, {page} }
            Drawer {}
            DialogHost {}
        }
    }
}

/// Uno's ResponsiveDrawerFlyoutStyle: from the right, 66% wide (33% above 1080) with rounded
/// left corners when wide; the whole window when narrow.
#[component(rerender)]
fn Drawer() -> Element {
    let store = use_store();
    let Some(sheet) = store.sheet.get() else { return Element::Empty };
    let pal = store.pal();
    let width = store.width.get();
    let body = match sheet {
        Sheet::Notifications => rsx! { pages::notifications::Notifications {} },
        Sheet::Filters => rsx! { pages::filters::Filters {} },
        Sheet::Profile(user) => rsx! { pages::profile::Profile { user } },
        Sheet::Settings => rsx! { pages::settings::SettingsPage {} },
    };
    let panel = border().name("Drawer").key(format!("{sheet:?}")).background(pal.background).clip_to_bounds(true).child(body);
    let panel = if width >= WIDE {
        let share = if width > WIDEST { 0.33 } else { 0.66 };
        panel.horizontal_alignment(HorizontalAlignment::Right).width(width * share).corner_radius(CornerRadius::new(20.0, 0.0, 0.0, 20.0))
    } else {
        panel
    };
    rsx! {
        Grid {
            Border { name: "Scrim", background: pal.scrim(), on_pointer_pressed: move |_| store.close_sheet() }
            {panel}
        }
    }
}

/// A ContentDialog with one button.
#[component(rerender)]
fn DialogHost() -> Element {
    let store = use_store();
    let Some(dialog) = store.dialog.get() else { return Element::Empty };
    let pal = store.pal();
    rsx! {
        Grid {
            Border { background: pal.scrim() }
            Border { name: "Dialog", background: pal.surface, corner_radius: 28.0, padding: 24.0, min_width: 280.0, max_width: 400.0, margin: 24.0,
                horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center,
                StackPanel { spacing: 16.0,
                    {ui::text(dialog.title.clone(), Type::HeadlineSmall, pal.on_surface)}
                    {ui::text(dialog.text.clone(), Type::BodyMedium, pal.on_surface_variant)}
                    Border { horizontal_alignment: HorizontalAlignment::Right,
                        {ui::text_button(pal, "OK", None, move || store.dialog.set(None)).name("DialogOk")}
                    }
                }
            }
        }
    }
}
