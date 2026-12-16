//! The main page: Home, Search and Favorites, with a bottom bar when narrow and a 120 px rail
//! when wide.

use crate::fonts;
use crate::icons::{icon, icon_filled, Icon};
use crate::pages::{favorites::FavoritesTab, home::Home, search::SearchTab};
use crate::store::{use_store, Sheet, Store, Tab};
use crate::ui;
use ferroui_base::layout::{HorizontalAlignment, Orientation, VerticalAlignment};
use ferroui_base::media::{Color, FontWeight};
use ferroui_view::prelude::*;

fn tab_icon(tab: Tab) -> Icon {
    match tab {
        Tab::Home => Icon::Home,
        Tab::Search => Icon::Search,
        Tab::Favorites => Icon::Heart,
    }
}

fn tab_button(store: Store, tab: Tab, current: Tab, rail: bool) -> Element {
    let pal = store.pal();
    let on = tab == current;
    let fg = if on { pal.primary } else { pal.muted };
    let glyph = if on && tab == Tab::Favorites {
        icon_filled(tab_icon(tab), 24.0, fg, Some(fg))
    } else {
        icon(tab_icon(tab), 24.0, fg)
    };
    let content = rsx! {
        StackPanel { spacing: 4.0, horizontal_alignment: HorizontalAlignment::Center,
            Border { width: 56.0, height: 32.0, corner_radius: 16.0, background: if on { pal.primary_soft } else { Color::from_argb(0, 0, 0, 0) },
                horizontal_alignment: HorizontalAlignment::Center,
                Border { horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center, {glyph} }
            }
            TextBlock { text: tab.label(), font_family: fonts::body(), font_size: 12.0,
                font_weight: if on { FontWeight::Bold } else { FontWeight::Medium }, foreground: fg,
                horizontal_alignment: HorizontalAlignment::Center }
        }
    };
    let b = button()
        .name(format!("Tab{}", tab.label()))
        .content(content)
        .padding((4.0, 8.0))
        .corner_radius(16.0)
        .automation_properties_name(tab.label())
        .on_click(move |_| store.show_tab(tab));
    if rail { b.width(96.0).into() } else { b.horizontal_alignment(HorizontalAlignment::Stretch).into() }
}

/// The bell with an unread count, and the user's avatar.
pub fn header_actions(store: Store) -> Vec<Element> {
    let pal = store.pal();
    let unread = store.unread();
    let name = store.me.with(|m| m.name.clone());
    let me = store.me.with(|m| m.id);
    let bell = rsx! {
        Grid {
            {ui::icon_button(pal, Icon::Bell, "Notifications", move || store.open(Sheet::Notifications)).name("Bell")}
            if unread > 0 {
                Border { name: "UnreadBadge", min_width: 18.0, height: 18.0, corner_radius: 9.0, background: pal.beet, padding: (5.0, 0.0),
                    horizontal_alignment: HorizontalAlignment::Right, vertical_alignment: VerticalAlignment::Top, margin: (0.0, 4.0, 2.0, 0.0),
                    is_hit_test_visible: false,
                    TextBlock { text: unread.to_string(), font_size: 11.0, font_weight: FontWeight::Bold, foreground: rgb(0xFFFFFF),
                        font_family: fonts::body(), horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center }
                }
            }
        }
    };
    let me_button = button()
        .name("MeButton")
        .content(ui::avatar(&name, 36.0))
        .corner_radius(18.0)
        .padding(4.0)
        .automation_properties_name("Your profile")
        .on_click(move |_| store.open(Sheet::Profile(me)))
        .into();
    ui::keyed(vec![bell, me_button])
}

#[component(rerender)]
pub fn MainPage() -> Element {
    let store = use_store();
    let pal = store.pal();
    let tab = store.tab.get();
    let narrow = store.narrow();
    let content = match tab {
        Tab::Home => rsx! { Home {} },
        Tab::Search => rsx! { SearchTab {} },
        Tab::Favorites => rsx! { FavoritesTab {} },
    };
    let content = rsx! { Border { key: format!("{tab:?}"), {content} } };
    let tabs: Vec<Element> = Tab::ALL.iter().map(|t| tab_button(store, *t, tab, !narrow)).collect();
    let tabs = crate::ui::keyed(tabs);
    if narrow {
        rsx! {
            Grid { row_definitions: [star(1.0), auto()],
                {content}
                Border { Grid.row: 1, name: "BottomBar", background: pal.surface, border_brush: pal.border, border_thickness: (0.0, 1.0, 0.0, 0.0),
                    padding: (8.0, 6.0, 8.0, 10.0),
                    UniformGrid { columns: 3, {tabs} }
                }
            }
        }
    } else {
        rsx! {
            Grid { column_definitions: [px(120.0), star(1.0)],
                Border { name: "Rail", background: pal.surface, border_brush: pal.border, border_thickness: (0.0, 0.0, 1.0, 0.0),
                    StackPanel { spacing: 12.0, margin: (0.0, 20.0, 0.0, 0.0), horizontal_alignment: HorizontalAlignment::Center,
                        Border { width: 48.0, height: 48.0, corner_radius: 14.0, background: pal.primary, horizontal_alignment: HorizontalAlignment::Center,
                            margin: (0.0, 0.0, 0.0, 20.0),
                            Border { horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center,
                                {icon(Icon::Ladle, 28.0, pal.accent)} }
                        }
                        StackPanel { spacing: 8.0, orientation: Orientation::Vertical, {tabs} }
                    }
                }
                Border { Grid.column: 1, {content} }
            }
        }
    }
}
