//! Uno's NotificationsPage, in the drawer: All / Unread / Read, grouped into Today, Yesterday
//! and Older.

use crate::icons::{icon, Icon};
use crate::model::{group_notifications, Notification, ReadFilter};
use crate::store::use_store;
use crate::theme::Palette;
use crate::ui::{self, NavStart, Type};
use ferroui_base::layout::{HorizontalAlignment, Orientation, VerticalAlignment};
use ferroui_controls::primitives::ScrollBarVisibility;
use ferroui_view::prelude::*;
use crate::ui::button;

pub const NO_NOTIFICATIONS: &str = "Notifications about your activity, updates, and community interactions will appear here. Stay tuned for recipe inspiration, comments, likes, and more as you engage with the community.";

fn row(pal: Palette, n: &Notification) -> Element {
    rsx! {
        Border { background: if n.read { pal.surface } else { pal.surface_tint }, corner_radius: 4.0, padding: 16.0,
            Grid { column_definitions: [auto(), star(1.0)], column_spacing: 16.0,
                Border { vertical_alignment: VerticalAlignment::Center, {icon(Icon::NotificationsActive, pal.primary)} }
                StackPanel { Grid.column: 1, spacing: 8.0, vertical_alignment: VerticalAlignment::Center,
                    {ui::text(n.title.clone(), Type::TitleSmall, pal.on_surface)}
                    {ui::text(n.description.clone(), Type::BodyMedium, pal.on_surface_medium())}
                }
            }
        }
    }
}

#[component(rerender)]
pub fn Notifications() -> Element {
    let store = use_store();
    let pal = store.pal();
    let filter = use_signal(|| ReadFilter::All);
    let current = filter.get();
    let items: Vec<Notification> = store.notifications.get().into_iter().filter(|n| current.keeps(n.read)).collect();
    let body = if items.is_empty() {
        let close = button()
            .name("CloseEmpty")
            .automation_properties_name("Close")
            .content(rsx! {
                StackPanel { orientation: Orientation::Horizontal, spacing: 8.0,
                    {icon(Icon::Close, pal.on_secondary_container)}
                    {ui::line("Close", Type::LabelLarge, pal.on_secondary_container).vertical_alignment(VerticalAlignment::Center)}
                }
            })
            .background(pal.secondary_container)
            .corner_radius(4.0)
            .padding((16.0, 10.0, 24.0, 10.0))
            .horizontal_alignment(HorizontalAlignment::Center)
            .on_click(move |_| store.close_sheet());
        ui::empty_state(store, "empty_notification", (72.0, 70.0), "No Notifications Yet", NO_NOTIFICATIONS, Some(close.into()))
    } else {
        let groups: Vec<Element> = group_notifications(&items, store.now)
            .into_iter()
            .map(|(day, list)| {
                let rows: Vec<Element> = list.iter().map(|n| row(pal, n)).collect();
                let rows = ui::keyed(rows);
                rsx! {
                    StackPanel { spacing: 16.0, margin: (0.0, 16.0),
                        {ui::text(day.label(), Type::LabelLarge, pal.on_surface)}
                        StackPanel { spacing: 8.0, {rows} }
                    }
                }
            })
            .collect();
        let groups = ui::keyed(groups);
        rsx! {
            ScrollViewer { horizontal_scroll_bar_visibility: ScrollBarVisibility::Disabled,
                StackPanel { margin: (0.0, 16.0), {groups} }
            }
        }
    };
    let tabs = ui::top_tabs(pal, &[(ReadFilter::All, "All"), (ReadFilter::Unread, "Unread"), (ReadFilter::Read, "Read")], current, move |f| filter.set(f));
    rsx! {
        Grid { name: "NotificationsPage", row_definitions: [auto(), star(1.0)],
            {ui::nav_bar(store, NavStart::Close("Notifications".into()), vec![])}
            Grid { Grid.row: 1, background: pal.background, margin: 16.0, row_definitions: [auto(), star(1.0)],
                {tabs}
                Border { Grid.row: 1, key: format!("{current:?}"), {body} }
            }
        }
    }
}
