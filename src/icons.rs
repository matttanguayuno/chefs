//! Ladle's own line icons, drawn on a 24 by 24 grid.

use ferroui_base::media::{Color, PenLineCap, PenLineJoin};
use ferroui_view::prelude::*;
use ferroui_view::PathData;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Home,
    Search,
    Heart,
    Bell,
    Back,
    Forward,
    Close,
    Clock,
    Flame,
    Level,
    Person,
    Share,
    Filter,
    Gear,
    Plus,
    ThumbUp,
    ThumbDown,
    Pin,
    Play,
    Pause,
    Check,
    Edit,
    Book,
    Map,
    Reset,
    Ladle,
    Chevron,
    Utensils,
}

fn data(icon: Icon) -> PathData {
    match icon {
        Icon::Home => path!("M3.5 11 L12 3.8 L20.5 11 M5.8 9.2 V20 H18.2 V9.2 M10 20 V14.5 H14 V20"),
        Icon::Search => path!("M10.5 4 A6.5 6.5 0 1 1 10.49 4 Z M15.4 15.4 L20.5 20.5"),
        Icon::Heart => path!("M12 20 C5.5 15.5 3 12 3 8.6 C3 6 5 4 7.4 4 C9.3 4 10.9 5.1 12 6.8 C13.1 5.1 14.7 4 16.6 4 C19 4 21 6 21 8.6 C21 12 18.5 15.5 12 20 Z"),
        Icon::Bell => path!("M6 16.5 V11 A6 6 0 0 1 18 11 V16.5 L19.5 18 H4.5 Z M10 20.5 H14"),
        Icon::Back => path!("M15 5 L8 12 L15 19"),
        Icon::Forward => path!("M9 5 L16 12 L9 19"),
        Icon::Close => path!("M6.5 6.5 L17.5 17.5 M17.5 6.5 L6.5 17.5"),
        Icon::Clock => path!("M12 3.5 A8.5 8.5 0 1 1 11.99 3.5 Z M12 7.5 V12 L15 14"),
        Icon::Flame => path!("M12 21 C8.2 21 5.8 18.4 5.8 15.2 C5.8 11.2 9.2 9.6 9.2 5 C11.6 6.4 13.2 8.6 13.2 11 C14.1 10.2 14.6 9.1 14.6 7.6 C17 9.6 18.2 12.2 18.2 15.2 C18.2 18.4 15.8 21 12 21 Z"),
        Icon::Level => path!("M5 20 V15 M12 20 V10 M19 20 V5"),
        Icon::Person => path!("M8 8 A4 4 0 1 1 16 8 A4 4 0 1 1 8 8 Z M4.5 20.5 C4.5 16.4 7.8 14 12 14 C16.2 14 19.5 16.4 19.5 20.5"),
        Icon::Share => path!("M12 3.5 V14.5 M7.5 8 L12 3.5 L16.5 8 M5.5 12.5 V20 H18.5 V12.5"),
        Icon::Filter => path!("M4 7 H13 M17 7 H20 M4 17 H7 M11 17 H20 M15 4.5 V9.5 M9 14.5 V19.5"),
        Icon::Gear => path!("M12 9 A3 3 0 1 1 11.99 9 Z M12 2.8 V5.2 M12 18.8 V21.2 M2.8 12 H5.2 M18.8 12 H21.2 M5.5 5.5 L7.2 7.2 M16.8 16.8 L18.5 18.5 M5.5 18.5 L7.2 16.8 M16.8 7.2 L18.5 5.5"),
        Icon::Plus => path!("M12 5 V19 M5 12 H19"),
        Icon::ThumbUp => path!("M7.5 10.5 V20 H4 V10.5 Z M7.5 10.5 L11 3.5 C12.6 3.5 13.6 4.7 13.2 6.4 L12.6 9 H18.4 C19.6 9 20.5 10.1 20.2 11.3 L18.7 18.4 C18.5 19.4 17.7 20 16.7 20 H7.5"),
        Icon::ThumbDown => path!("M7.5 13.5 V4 H4 V13.5 Z M7.5 13.5 L11 20.5 C12.6 20.5 13.6 19.3 13.2 17.6 L12.6 15 H18.4 C19.6 15 20.5 13.9 20.2 12.7 L18.7 5.6 C18.5 4.6 17.7 4 16.7 4 H7.5"),
        Icon::Pin => path!("M12 21 C8.2 16.6 5.8 13 5.8 9.8 A6.2 6.2 0 0 1 18.2 9.8 C18.2 13 15.8 16.6 12 21 Z M12 7.6 A2.2 2.2 0 1 1 11.99 7.6 Z"),
        Icon::Play => path!("M8 5 L19 12 L8 19 Z"),
        Icon::Pause => path!("M8.5 5 V19 M15.5 5 V19"),
        Icon::Check => path!("M5 12.5 L10 17.5 L19 7"),
        Icon::Edit => path!("M4.5 19.5 L5.3 15.7 L15.5 5.5 L18.5 8.5 L8.3 18.7 Z M13.5 7.5 L16.5 10.5"),
        Icon::Book => path!("M5.5 18 V5.5 A1.5 1.5 0 0 1 7 4 H18.5 V16 H7 A1.5 1.5 0 0 0 5.5 18 A1.5 1.5 0 0 0 7 19.5 H18.5 V16 M9 8 H15"),
        Icon::Map => path!("M3.5 6.5 L9 4.5 L15 6.5 L20.5 4.5 V17.5 L15 19.5 L9 17.5 L3.5 19.5 Z M9 4.5 V17.5 M15 6.5 V19.5"),
        Icon::Reset => path!("M5 12 A7 7 0 1 0 7.1 7 M5 4 V8.5 H9.5"),
        Icon::Ladle => path!("M17.5 3 L11.5 12 M3.5 12 H16.5 A6.5 6.5 0 0 1 3.5 12 Z"),
        Icon::Chevron => path!("M6 9 L12 15 L18 9"),
        Icon::Utensils => path!("M7 3 V21 M4.5 3 V8.5 A2.5 2.5 0 0 0 9.5 8.5 V3 M16.5 21 V3 C14.5 4.5 13.8 7.5 13.8 11 H16.5"),
    }
}

/// An icon `size` pixels square in `color`. Filled icons (a set heart, play) take `fill`.
pub fn icon(icon: Icon, size: f64, color: Color) -> Element {
    icon_filled(icon, size, color, None)
}

pub fn icon_filled(icon: Icon, size: f64, color: Color, fill: Option<Color>) -> Element {
    let path = path()
        .data(data(icon))
        .stroke(color)
        .stroke_thickness(1.8)
        .stroke_line_cap(PenLineCap::Round)
        .stroke_join(PenLineJoin::Round);
    let path = match fill {
        Some(fill) => path.fill(fill),
        None => path,
    };
    let canvas = rsx! { Canvas { width: 24.0, height: 24.0, {path} } };
    viewbox_of(canvas).width(size).height(size).is_hit_test_visible(false).into()
}

/// A Viewbox that scales `child`; its child is a property, not content.
pub fn viewbox_of(child: Element) -> El<ferroui_controls::Viewbox> {
    viewbox().set(ferroui_controls::Viewbox::child_property(), child)
}
