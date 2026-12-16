//! Uno's SettingsPage, opened from the profile in the same drawer: Personal Information (name,
//! email, mobile number) and Application settings (notifications, theme).

use crate::icons::{icon, Icon};
use crate::model::digits_only;
use crate::store::use_store;
use crate::theme::ThemeChoice;
use crate::ui::{self, NavStart, Type};
use ferroui_base::layout::{HorizontalAlignment, Orientation, VerticalAlignment};
use ferroui_controls::primitives::ScrollBarVisibility;
use ferroui_view::prelude::*;

#[component(rerender)]
pub fn SettingsPage() -> Element {
    let store = use_store();
    let pal = store.pal();
    let me = store.me.get_untracked();
    let name = use_signal(|| me.name.clone());
    let email = use_signal(|| me.email.clone());
    let phone = use_signal(|| me.phone.clone());
    // The fields edit the profile as they change, as Uno's two-way bindings do.
    use_effect_with((name.get(), email.get(), phone.get()), move |(n, e, p)| {
        let digits = digits_only(p);
        if &digits != p {
            phone.set(digits);
            return;
        }
        store.me.update(|m| {
            m.name = n.clone();
            m.email = e.clone();
            m.phone = p.clone();
        });
    });
    let notify = store.notify.get();
    let theme_index = use_signal(|| ThemeChoice::ALL.iter().position(|t| *t == store.theme.get_untracked()).unwrap_or(0) as i32);
    use_effect_with(theme_index.get(), move |i| {
        if let Some(choice) = ThemeChoice::ALL.get(*i as usize) {
            if store.theme.get_untracked() != *choice {
                store.set_theme(*choice);
            }
        }
    });
    let setting = |glyph: Icon, label: &str, control: Element| -> Element {
        rsx! {
            Grid { column_definitions: [star(1.0), auto()],
                StackPanel { orientation: Orientation::Horizontal, spacing: 16.0, margin: 16.0,
                    {icon(glyph, pal.primary)}
                    {ui::text(label.to_string(), Type::TitleMedium, pal.on_surface).vertical_alignment(VerticalAlignment::Center)}
                }
                Border { Grid.column: 1, vertical_alignment: VerticalAlignment::Center, {control} }
            }
        }
    };
    let switch = rsx! {
        ToggleSwitch { name: "NotifySwitch", is_checked: notify, on_content: "", off_content: "", min_width: 0.0,
            automation_properties_name: "Notifications", on_click: move |_| store.set_notify(!store.notify.get_untracked()) }
    };
    let combo = rsx! {
        ComboBox { name: "ThemeCombo", selected_index: theme_index.two_way(), horizontal_alignment: HorizontalAlignment::Right, min_width: 120.0,
            for t in ThemeChoice::ALL { {t.label()} }
        }
    };
    rsx! {
        Grid { name: "SettingsPage", row_definitions: [auto(), star(1.0)],
            {ui::nav_bar(store, NavStart::Back("Settings".into()), vec![])}
            ScrollViewer { Grid.row: 1, horizontal_scroll_bar_visibility: ScrollBarVisibility::Disabled,
                StackPanel { margin: (16.0, 24.0), spacing: 16.0,
                    {ui::text("Personal Information", Type::BodyLarge, pal.on_background).margin(8.0)}
                    Border { background: pal.surface, corner_radius: 8.0, padding: 16.0,
                        StackPanel { spacing: 16.0,
                            {ui::text_field(pal, name, "Name", Some((Icon::PersonOutline, pal.primary)))}
                            {ui::text_field(pal, email, "Email", Some((Icon::MailOutline, pal.primary)))}
                            {ui::text_field(pal, phone, "Mobile Number", Some((Icon::PhoneIphone, pal.primary)))}
                        }
                    }
                    {ui::text("Application settings ", Type::BodyLarge, pal.on_background).margin(8.0)}
                    Border { background: pal.surface, corner_radius: 8.0, padding: 16.0,
                        StackPanel { spacing: 16.0,
                            {setting(Icon::NotificationsNone, "Notifications", switch)}
                            {setting(Icon::Theme, "Theme", combo)}
                        }
                    }
                }
            }
        }
    }
}
