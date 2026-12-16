//! Notifications: All, Unread or Read, grouped Today, Yesterday and Older by calendar date.

use crate::icons::{icon, Icon};
use crate::model::{group_notifications, ReadFilter};
use crate::pages::{scroll, settings::sheet_header};
use crate::store::use_store;
use crate::ui::{self, Kind};
use ferroui_base::layout::{HorizontalAlignment, VerticalAlignment};
use ferroui_base::media::{Color, FontWeight};
use ferroui_view::prelude::*;

#[component(rerender)]
pub fn Notifications() -> Element {
    let store = use_store();
    let pal = store.pal();
    let filter = use_signal(|| ReadFilter::All);
    let f = filter.get();
    let items = store.notifications.get();
    let groups = group_notifications(&items, f, store.now);
    let unread = store.unread();
    let parts: Vec<(ReadFilter, String)> = ReadFilter::ALL.iter().map(|r| (*r, r.label().to_string())).collect();
    let sections: Vec<Element> = groups
        .into_iter()
        .map(|(day, list)| {
            let rows: Vec<Element> = list
                .into_iter()
                .map(|n| {
                    let id = n.id;
                    let time = if day == crate::model::DayGroup::Older { n.at.format("%-d %b").to_string() } else { n.at.format("%H:%M").to_string() };
                    let content = rsx! {
                        Grid { column_definitions: [auto(), star(1.0), auto()],
                            Border { width: 40.0, height: 40.0, corner_radius: 20.0, background: if n.read { pal.sunken } else { pal.primary_soft },
                                vertical_alignment: VerticalAlignment::Top,
                                Border { horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center,
                                    {icon(Icon::Bell, 20.0, if n.read { pal.muted } else { pal.primary })} }
                            }
                            StackPanel { Grid.column: 1, margin: (12.0, 0.0), spacing: 2.0,
                                {ui::label(n.title.clone(), 15.0, pal.text, if n.read { FontWeight::Medium } else { FontWeight::Bold })}
                                {ui::body(n.text.clone(), 14.0, pal.muted)}
                                {ui::label(time, 12.0, pal.muted, FontWeight::Normal)}
                            }
                            Border { Grid.column: 2, width: 10.0, height: 10.0, corner_radius: 5.0, vertical_alignment: VerticalAlignment::Top, margin: (0.0, 6.0, 0.0, 0.0),
                                background: if n.read { Color::from_argb(0, 0, 0, 0) } else { pal.beet } }
                        }
                    };
                    button()
                        .name(format!("Notification{id}"))
                        .content(content)
                        .horizontal_content_alignment(HorizontalAlignment::Stretch)
                        .padding(10.0)
                        .corner_radius(14.0)
                        .automation_properties_name(format!("{}{}", n.title, if n.read { "" } else { ", unread" }))
                        .on_click(move |_| store.mark_read(id))
                        .into()
                })
                .collect();
            let rows = crate::ui::keyed(rows);
            rsx! { StackPanel { name: format!("Group{}", day.label()), spacing: 4.0,
                {ui::label(day.label(), 13.0, pal.primary, FontWeight::Bold)}
                {rows} } }
        })
        .collect();
    let sections = crate::ui::keyed(sections);
    let body = if sections.is_empty() {
        ui::empty_state(pal, Icon::Bell, "All caught up", match f {
            ReadFilter::Unread => "You've read everything.",
            _ => "Nothing here yet.",
        })
    } else {
        rsx! { StackPanel { spacing: 18.0, {sections} } }
    };
    rsx! {
        Grid { row_definitions: [auto(), auto(), star(1.0)],
            {sheet_header(store, "Notifications")}
            Grid { Grid.row: 1, column_definitions: [star(1.0), auto()], margin: (24.0, 0.0, 16.0, 8.0),
                {ui::tab_bar(pal, &parts, f, move |r| filter.set(r))}
                Border { Grid.column: 1, vertical_alignment: VerticalAlignment::Top,
                    {ui::button_el(pal, Kind::Quiet, "Mark all read", None, unread > 0, move || store.mark_all_read()).name("MarkAllRead")
                        .min_height(36.0).padding((10.0, 6.0))} }
            }
            Border { Grid.row: 2, {scroll(rsx! { Border { margin: (14.0, 8.0, 14.0, 24.0), {body} } })} }
        }
    }
}

