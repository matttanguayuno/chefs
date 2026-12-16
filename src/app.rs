//! The root: the page on top of the back stack, and above it the sheet, the dialog and the
//! toast. Records the window width so pages can switch between narrow and wide layouts.

use crate::fonts;
use crate::icons::{icon, Icon};
use crate::pages;
use crate::store::{use_store, Route, Sheet};
use crate::theme::ThemeChoice;
use ferroui_base::styling::ThemeVariant;
use crate::ui::{self, Kind};
use ferroui_base::layout::{HorizontalAlignment, VerticalAlignment};
use ferroui_base::media::FontWeight;
use ferroui_base::threading::{DispatcherPriority, DispatcherTimer};
use ferroui_base::Visual;
use ferroui_view::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

#[component(rerender)]
pub fn App() -> Element {
    let store = use_store();
    // With the System theme, the platform's variant decides Ladle's palette too.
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
        Route::Main => rsx! { pages::main::MainPage {} },
        Route::Recipe(id) => rsx! { pages::recipe::RecipePage { id } },
        Route::Cooking(id) => rsx! { pages::cooking::Cooking { id } },
        Route::Cookbook(id) => rsx! { pages::favorites::CookbookPage { id } },
        Route::Map => rsx! { pages::map::MapPage {} },
    };
    rsx! {
        Grid { name: "Root", background: pal.background,
            on_changed(Visual::bounds_property(), move |rect| {
                let w = rect.width;
                if (store.width.get_untracked() - w).abs() > 0.5 {
                    store.width.set(w);
                }
            }),
            Border { key: route.key(), {page} }
            SheetHost {}
            DialogHost {}
            ToastHost {}
        }
    }
}

/// The open sheet: a drawer from the right when wide, a sheet from the bottom when narrow.
#[component(rerender)]
fn SheetHost() -> Element {
    let store = use_store();
    let Some(sheet) = store.sheet.get() else { return Element::Empty };
    let pal = store.pal();
    let narrow = store.narrow();
    let body = match sheet.clone() {
        Sheet::Notifications => rsx! { pages::notifications::Notifications {} },
        Sheet::Filters => rsx! { pages::filters::Filters {} },
        Sheet::Profile(user) => rsx! { pages::profile::Profile { user } },
        Sheet::Settings => rsx! { pages::settings::SettingsSheet {} },
        Sheet::CookbookEditor(id) => rsx! { pages::favorites::CookbookEditor { id } },
    };
    let panel = border()
        .name("Sheet")
        .key(format!("{sheet:?}"))
        .background(pal.surface)
        .child(body);
    let panel = if narrow {
        panel
            .vertical_alignment(VerticalAlignment::Bottom)
            .max_height(store.width.get() * 4.0)
            .margin((0.0, 48.0, 0.0, 0.0))
            .corner_radius(ferroui_base::CornerRadius::new(24.0, 24.0, 0.0, 0.0))
    } else {
        panel.horizontal_alignment(HorizontalAlignment::Right).width(440.0).corner_radius(ferroui_base::CornerRadius::new(24.0, 0.0, 0.0, 24.0))
    };
    rsx! {
        Grid {
            Border { name: "Scrim", background: pal.scrim, on_pointer_pressed: move |_| store.close_sheet() }
            {panel}
        }
    }
}

/// A message that must be dismissed.
#[component(rerender)]
fn DialogHost() -> Element {
    let store = use_store();
    let Some(dialog) = store.dialog.get() else { return Element::Empty };
    let pal = store.pal();
    rsx! {
        Grid {
            Border { background: pal.scrim }
            Border { name: "Dialog", background: pal.raised, corner_radius: 22.0, padding: 24.0, max_width: 380.0, margin: 24.0,
                horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center,
                StackPanel { spacing: 12.0,
                    {ui::heading(dialog.title.clone(), 20.0, pal.text)}
                    {ui::body(dialog.text.clone(), 15.0, pal.muted)}
                    Border { horizontal_alignment: HorizontalAlignment::Right, margin: (0.0, 8.0, 0.0, 0.0),
                        {ui::button_el(pal, Kind::Primary, "OK", None, true, move || store.dialog.set(None)).name("DialogOk")}
                    }
                }
            }
        }
    }
}

/// A short confirmation at the bottom that goes away by itself.
#[component(rerender)]
fn ToastHost() -> Element {
    let store = use_store();
    let timer = use_hook(|| Rc::new(RefCell::new(None)));
    let text = store.toast.get();
    use_effect_with(text.clone(), move |text| {
        if text.is_some() {
            let sub = DispatcherTimer::run_once(move || store.toast.set(None), Duration::from_millis(2600), DispatcherPriority::NORMAL);
            *timer.borrow_mut() = Some(sub);
        }
    });
    let Some(text) = text else { return Element::Empty };
    let pal = store.pal();
    let bottom = if store.narrow() && store.route() == Route::Main { 92.0 } else { 28.0 };
    rsx! {
        Border { name: "Toast", background: if pal.dark { pal.raised } else { pal.text }, corner_radius: 22.0, padding: (18.0, 11.0),
            horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Bottom, margin: (24.0, 0.0, 24.0, bottom),
            is_hit_test_visible: false,
            StackPanel { orientation: ferroui_base::layout::Orientation::Horizontal, spacing: 8.0,
                {icon(Icon::Check, 18.0, if pal.dark { pal.primary } else { pal.accent })}
                TextBlock { text, foreground: if pal.dark { pal.text } else { pal.background }, font_family: fonts::body(),
                    font_weight: FontWeight::SemiBold, font_size: 14.0, vertical_alignment: VerticalAlignment::Center }
            }
        }
    }
}
