//! Settings: name, email and phone; the notifications switch; theme System, Light or Dark.
//! Also the header every sheet uses.

use crate::icons::Icon;
use crate::pages::scroll;
use crate::store::{use_store, Sheet, Store};
use crate::theme::ThemeChoice;
use crate::ui::{self, Kind};
use ferroui_base::layout::{HorizontalAlignment, VerticalAlignment};
use ferroui_base::media::FontWeight;
use ferroui_view::prelude::*;

/// A sheet's title with a close button.
pub fn sheet_header(store: Store, title: &str) -> Element {
    let pal = store.pal();
    let title = title.to_string();
    rsx! {
        Grid { column_definitions: [star(1.0), auto()], margin: (24.0, 16.0, 12.0, 8.0),
            Border { vertical_alignment: VerticalAlignment::Center, {ui::heading(title, 22.0, pal.text)} }
            Border { Grid.column: 1, {ui::icon_button(pal, Icon::Close, "Close", move || store.close_sheet()).name("CloseSheet")} }
        }
    }
}

#[component(rerender)]
pub fn SettingsSheet() -> Element {
    let store = use_store();
    let pal = store.pal();
    let me = store.me.get_untracked();
    let name = use_signal(|| me.name.clone());
    let email = use_signal(|| me.email.clone());
    let phone = use_signal(|| me.phone.clone());
    // Edits go to the store as they are typed, so the avatar and greeting follow.
    use_effect(move || {
        let (n, e, p) = (name.get(), email.get(), phone.get());
        untrack(|| {
            store.me.update(|m| {
                if !n.trim().is_empty() {
                    m.name = n.trim().to_string();
                }
                m.email = e;
                m.phone = p;
            })
        });
    });
    let notify = store.notify.get();
    let theme = store.theme.get();
    let themes: Vec<Element> = ThemeChoice::ALL.iter().map(|t| {
        let t = *t;
        ui::chip(pal, t.label(), theme == t, move || store.set_theme(t))
    }).collect();
    let themes = crate::ui::keyed(themes);
    let me_id = me.id;
    let body = rsx! {
        StackPanel { spacing: 22.0, margin: (24.0, 8.0, 24.0, 24.0),
            {ui::label("Your details", 16.0, pal.text, FontWeight::Bold)}
            {crate::pages::login::field(store, "SettingsName", "Full name", name, false)}
            {crate::pages::login::field(store, "SettingsEmail", "Email", email, false)}
            {crate::pages::login::field(store, "SettingsPhone", "Phone", phone, false)}
            Border { height: 1.0, background: pal.border }
            Grid { column_definitions: [star(1.0), auto()],
                StackPanel { spacing: 2.0,
                    {ui::label("Notifications", 16.0, pal.text, FontWeight::Bold)}
                    {ui::body("New recipes from cooks you follow, and replies to your reviews.", 13.0, pal.muted)}
                }
                ToggleSwitch { name: "NotifySwitch", Grid.column: 1, is_checked: notify, on_content: "", off_content: "", min_width: 0.0,
                    vertical_alignment: VerticalAlignment::Center, automation_properties_name: "Notifications",
                    on_click: move |_| store.set_notify(!store.notify.get_untracked()) }
            }
            Border { height: 1.0, background: pal.border }
            StackPanel { spacing: 10.0,
                {ui::label("Theme", 16.0, pal.text, FontWeight::Bold)}
                WrapPanel { name: "ThemeChoices", item_spacing: 8.0, line_spacing: 8.0, {themes} }
            }
            Border { height: 1.0, background: pal.border }
            {ui::button_el(pal, Kind::Secondary, "Back to profile", Some(Icon::Person), true, move || store.open(Sheet::Profile(me_id)))
                .horizontal_alignment(HorizontalAlignment::Left)}
            {ui::button_el(pal, Kind::Quiet, "Sign out", None, true, move || store.sign_out()).name("SignOut")
                .horizontal_alignment(HorizontalAlignment::Left)}
        }
    };
    rsx! {
        Grid { row_definitions: [auto(), star(1.0)],
            {sheet_header(store, "Settings")}
            Border { Grid.row: 1, {scroll(body)} }
        }
    }
}
