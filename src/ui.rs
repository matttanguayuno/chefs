//! The building blocks every screen uses: the button theme, buttons, chips, cards, avatars,
//! headings, and the drawn dish illustrations.

use crate::fonts;
use crate::icons::{icon, icon_filled, Icon};
use crate::model::{duration_label, Recipe};
use crate::store::Store;
use crate::theme::{alpha, hex, mix, Palette};
use ferroui_base::input::{Cursor, InputElement, StandardCursorType};
use ferroui_base::layout::{HorizontalAlignment, Orientation, VerticalAlignment};
use ferroui_base::media::{Color, FontWeight, Stretch, TextTrimming, TextWrapping};

pub fn ellipsis() -> Rc<dyn TextTrimming> {
    <dyn TextTrimming>::character_ellipsis()
}
use ferroui_base::styling::ControlTheme;
use ferroui_base::{Ref, Visual};
use ferroui_controls::presenters::ContentPresenter;
use ferroui_controls::primitives::TemplatedControl;
use ferroui_controls::{Border, Button, ContentControl, Decorator};
use ferroui_view::prelude::*;
use std::rc::Rc;

/// One theme for every `Button`: a border with the button's background, corners and padding.
/// Hover, press, focus and disabled are styled here once.
pub fn button_theme() -> Ref<ControlTheme> {
    control_theme::<Button>()
        .set(TemplatedControl::background_property(), Color::from_argb(0, 0, 0, 0))
        .set(TemplatedControl::padding_property(), ferroui_base::Thickness::uniform(0.0))
        .set(InputElement::cursor_property(), Some(Cursor::new(StandardCursorType::Hand)))
        .set(ContentControl::horizontal_content_alignment_property(), HorizontalAlignment::Center)
        .set(ContentControl::vertical_content_alignment_property(), VerticalAlignment::Center)
        .template(|| {
            border()
                .name("PART_Border")
                .template_bind(Border::background_property(), TemplatedControl::background_property())
                .template_bind(Border::border_brush_property(), TemplatedControl::border_brush_property())
                .template_bind(Border::border_thickness_property(), TemplatedControl::border_thickness_property())
                .template_bind(Border::corner_radius_property(), TemplatedControl::corner_radius_property())
                .template_bind(Decorator::padding_property(), TemplatedControl::padding_property())
                .child(
                    content_presenter()
                        .name("PART_ContentPresenter")
                        .template_bind(ContentPresenter::content_property(), ContentControl::content_property())
                        .template_bind(
                            ContentPresenter::horizontal_content_alignment_property(),
                            ContentControl::horizontal_content_alignment_property(),
                        )
                        .template_bind(
                            ContentPresenter::vertical_content_alignment_property(),
                            ContentControl::vertical_content_alignment_property(),
                        ),
                )
                .into_element()
        })
        .nested(style(nesting().pointer_over()).set(Visual::opacity_property(), 0.86))
        .nested(style(nesting().pressed()).set(Visual::opacity_property(), 0.7))
        .nested(style(nesting().disabled()).set(Visual::opacity_property(), 0.38))
        .build()
}

pub fn heading(text: impl Into<String>, size: f64, color: Color) -> Element {
    let text: String = text.into();
    rsx! {
        TextBlock { text, font_size: size, font_family: fonts::heading(), font_weight: FontWeight::Bold, foreground: color,
            text_wrapping: TextWrapping::Wrap }
    }
}

pub fn body(text: impl Into<String>, size: f64, color: Color) -> Element {
    let text: String = text.into();
    rsx! {
        TextBlock { text, font_size: size, font_family: fonts::body(), foreground: color, text_wrapping: TextWrapping::Wrap,
            line_height: size * 1.45 }
    }
}

pub fn label(text: impl Into<String>, size: f64, color: Color, weight: FontWeight) -> Element {
    let text: String = text.into();
    rsx! {
        TextBlock { text, font_size: size, font_family: fonts::body(), font_weight: weight, foreground: color,
            text_trimming: ellipsis(), vertical_alignment: VerticalAlignment::Center }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Pine green, for the one main action.
    Primary,
    /// An outline.
    Secondary,
    /// Text only.
    Quiet,
}

/// A text button, optionally with an icon before the text.
pub fn button_el(
    pal: Palette,
    kind: Kind,
    text: impl Into<String>,
    glyph: Option<Icon>,
    enabled: bool,
    on: impl Fn() + 'static,
) -> El<Button> {
    let text: String = text.into();
    let (bg, fg, border) = match kind {
        Kind::Primary => (pal.primary, pal.on_primary, pal.primary),
        Kind::Secondary => (Color::from_argb(0, 0, 0, 0), pal.text, pal.border),
        Kind::Quiet => (Color::from_argb(0, 0, 0, 0), pal.primary, Color::from_argb(0, 0, 0, 0)),
    };
    let content = rsx! {
        StackPanel { orientation: Orientation::Horizontal, spacing: 8.0,
            if let Some(g) = glyph { {icon(g, 18.0, fg)} }
            TextBlock { text: text.clone(), font_family: fonts::body(), font_weight: FontWeight::SemiBold, font_size: 15.0,
                foreground: fg, vertical_alignment: VerticalAlignment::Center }
        }
    };
    button()
        .content(content)
        .background(bg)
        .border_brush(border)
        .border_thickness(if kind == Kind::Secondary { 1.5 } else { 0.0 })
        .corner_radius(22.0)
        .padding((20.0, 11.0))
        .min_height(44.0)
        .is_enabled(enabled)
        .automation_properties_name(text)
        .on_click(move |_| on())
}

/// A round icon-only button with a spoken name.
pub fn icon_button(pal: Palette, glyph: Icon, name: &str, on: impl Fn() + 'static) -> El<Button> {
    button()
        .content(icon(glyph, 22.0, pal.text))
        .width(44.0)
        .height(44.0)
        .corner_radius(22.0)
        .automation_properties_name(name.to_string())
        .tool_tip_tip(name.to_string())
        .on_click(move |_| on())
}

/// An icon button on a soft disc, for use over pictures.
pub fn disc_button(pal: Palette, glyph: Icon, name: &str, fill: Option<Color>, on: impl Fn() + 'static) -> Element {
    button()
        .content(icon_filled(glyph, 20.0, fill.unwrap_or(pal.text), fill))
        .width(40.0)
        .height(40.0)
        .corner_radius(20.0)
        .background(alpha(pal.surface, 230))
        .name(name.split_whitespace().next().unwrap_or("").to_string())
        .automation_properties_name(name.to_string())
        .tool_tip_tip(name.to_string())
        .on_click(move |_| on())
        .into()
}

/// A chip that is either selected or not.
pub fn chip(pal: Palette, text: impl Into<String>, selected: bool, on: impl Fn() + 'static) -> Element {
    let text: String = text.into();
    let (bg, fg, border) =
        if selected { (pal.primary, pal.on_primary, pal.primary) } else { (pal.surface, pal.text, pal.border) };
    let id: String = text.chars().filter(|c| c.is_alphanumeric()).collect();
    button()
        .name(format!("Chip{id}"))
        .content(
            stack_panel()
                .orientation(Orientation::Horizontal)
                .spacing(6.0)
                .child(if selected { icon(Icon::Check, 14.0, fg) } else { Element::Empty })
                .child(label(text.clone(), 14.0, fg, FontWeight::Medium)),
        )
        .background(bg)
        .border_brush(border)
        .border_thickness(1.0)
        .corner_radius(18.0)
        .padding((14.0, 7.0))
        .automation_properties_name(text)
        .on_click(move |_| on())
        .into()
}

/// A round avatar with initials, coloured from the name.
pub fn avatar(name: &str, size: f64) -> Element {
    let palette = [0x1F5C4A, 0x9B2F55, 0xC8553D, 0x3C7FA8, 0xA8743F, 0x5C9E5A, 0x6A2C70, 0xD98E3F];
    let index = name.bytes().fold(0usize, |a, b| a.wrapping_mul(31).wrapping_add(b as usize)) % palette.len();
    let initials = crate::model::initials(name);
    rsx! {
        Border { width: size, height: size, corner_radius: size / 2.0, background: rgb(palette[index]),
            TextBlock { text: initials, foreground: rgb(0xFFFFFF), font_family: fonts::heading(), font_weight: FontWeight::Bold,
                font_size: size * 0.38, horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center }
        }
    }
}

/// A rounded surface.
pub fn card(pal: Palette, child: Element) -> El<Border> {
    border()
        .background(pal.surface)
        .corner_radius(18.0)
        .border_brush(pal.border)
        .border_thickness(if pal.dark { 1.0 } else { 0.0 })
        .box_shadow(if pal.dark { shadow(0.0, 0.0, 0.0, Color::from_argb(0, 0, 0, 0)) } else { shadow(0.0, 2.0, 10.0, Color::from_argb(24, 10, 40, 30)) })
        .child(child)
}

/// A hand-drawn-looking dish seen from above, in the recipe's three colours. Fills its box.
pub fn dish(recipe: &Recipe, corner: f64) -> Element {
    let [a, b, c] = [hex(&recipe.colors[0]), hex(&recipe.colors[1]), hex(&recipe.colors[2])];
    let back = mix(c, rgb(0x000000), 0.06);
    let mut seed = recipe.id.wrapping_mul(2654435761);
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed % 1000) as f64 / 1000.0
    };
    // Plate centred at (160, 100) on a 320 by 200 canvas.
    let mut food = Vec::new();
    for i in 0..7 {
        let angle = i as f64 / 7.0 * std::f64::consts::TAU + next() * 0.6;
        let r = 18.0 + next() * 22.0;
        let size = 22.0 + next() * 20.0;
        let (x, y) = (160.0 + angle.cos() * r - size / 2.0, 100.0 + angle.sin() * r * 0.92 - size / 2.0);
        let fill = if i % 3 == 0 { b } else { a };
        food.push(rsx! { Ellipse { width: size, height: size * (0.8 + next() * 0.3), fill: fill, Canvas.left: x, Canvas.top: y } });
    }
    for _ in 0..6 {
        let angle = next() * std::f64::consts::TAU;
        let r = next() * 40.0;
        let (x, y) = (160.0 + angle.cos() * r, 100.0 + angle.sin() * r);
        food.push(rsx! { Ellipse { width: 7.0, height: 7.0, fill: mix(b, rgb(0x1F5C4A), 0.6), Canvas.left: x, Canvas.top: y } });
    }
    let food = keyed(food);
    let side = next() > 0.5;
    let sx = if side { 36.0 } else { 236.0 };
    rsx! {
        Border { corner_radius: corner, clip_to_bounds: true,
            background: linear_gradient(&[(0.0, mix(c, rgb(0xFFFFFF), 0.25)), (1.0, back)]),
            {crate::icons::viewbox_of(rsx! {
                Canvas { width: 320.0, height: 200.0,
                    // A cloth corner and a small side bowl.
                    Rectangle { width: 70.0, height: 200.0, fill: alpha(b, 40), Canvas.left: if side { 250.0 } else { 0.0 }, Canvas.top: 0.0 }
                    Ellipse { width: 50.0, height: 50.0, fill: rgb(0xFFFFFF), opacity: 0.85, Canvas.left: sx, Canvas.top: 26.0 }
                    Ellipse { width: 34.0, height: 34.0, fill: b, Canvas.left: sx + 8.0, Canvas.top: 34.0 }
                    // The plate, its shadow and rim.
                    Ellipse { width: 150.0, height: 150.0, fill: alpha(rgb(0x000000), 30), Canvas.left: 88.0, Canvas.top: 30.0 }
                    Ellipse { width: 150.0, height: 150.0, fill: rgb(0xFBFAF6), Canvas.left: 85.0, Canvas.top: 25.0 }
                    Ellipse { width: 118.0, height: 118.0, fill: mix(c, rgb(0xFFFFFF), 0.5), Canvas.left: 101.0, Canvas.top: 41.0 }
                    {food}
                    // A spoon.
                    Rectangle { width: 8.0, height: 70.0, radius_x: 4.0, radius_y: 4.0, fill: rgb(0xC9CDD0), Canvas.left: if side { 52.0 } else { 260.0 }, Canvas.top: 110.0 }
                    Ellipse { width: 22.0, height: 30.0, fill: rgb(0xD8DCDF), Canvas.left: if side { 45.0 } else { 253.0 }, Canvas.top: 86.0 }
                }
            }).stretch(Stretch::UniformToFill)}
        }
    }
}

/// Small facts with icons: time, difficulty, calories.
pub fn facts(pal: Palette, recipe: &Recipe, size: f64) -> Element {
    let fact = |g: Icon, t: String| {
        rsx! {
            StackPanel { orientation: Orientation::Horizontal, spacing: 4.0,
                {icon(g, size + 2.0, pal.muted)}
                {label(t, size, pal.muted, FontWeight::Medium)}
            }
        }
    };
    rsx! {
        WrapPanel { item_spacing: 12.0, line_spacing: 4.0,
            {fact(Icon::Clock, duration_label(recipe.minutes))}
            {fact(Icon::Level, recipe.difficulty.label().to_string())}
            {fact(Icon::Flame, format!("{} kcal", recipe.calories))}
        }
    }
}

/// A recipe card: picture, favourite button, name and facts. `width` None stretches.
pub fn recipe_card(store: Store, recipe: &Recipe, width: Option<f64>, picture: f64) -> Element {
    let pal = store.pal();
    let id = recipe.id;
    let fav = store.is_favourite(id);
    let name = recipe.name.clone();
    let category = store.catalogue.category(recipe.category).name.clone();
    let content = rsx! {
        StackPanel { spacing: 0.0,
            Grid { height: picture,
                {dish(recipe, 18.0)}
                Border { horizontal_alignment: HorizontalAlignment::Right, vertical_alignment: VerticalAlignment::Top, margin: 10.0,
                    {disc_button(pal, Icon::Heart, if fav { "Remove from favourites" } else { "Add to favourites" },
                        if fav { Some(pal.beet) } else { None }, move || store.toggle_favourite(id))}
                }
            }
            StackPanel { margin: (14.0, 12.0, 14.0, 14.0), spacing: 6.0,
                {label(category.to_uppercase(), 11.0, pal.primary, FontWeight::Bold)}
                TextBlock { text: name.clone(), font_family: fonts::heading(), font_weight: FontWeight::Bold, font_size: 17.0,
                    foreground: pal.text, text_trimming: ellipsis() }
                {facts(pal, recipe, 12.0)}
            }
        }
    };
    let b = button()
        .name(format!("Card{id}"))
        .content(card(pal, content))
        .horizontal_content_alignment(HorizontalAlignment::Stretch)
        .vertical_content_alignment(VerticalAlignment::Top)
        .corner_radius(18.0)
        .automation_properties_name(name)
        .on_click(move |_| store.go(crate::store::Route::Recipe(id)));
    match width {
        Some(w) => b.width(w).into(),
        None => b.into(),
    }
}

/// A short row: small picture, name, facts. For lists.
pub fn recipe_row(store: Store, recipe: &Recipe) -> Element {
    let pal = store.pal();
    let id = recipe.id;
    let name = recipe.name.clone();
    let content = rsx! {
        Grid { column_definitions: [px(88.0), star(1.0)], height: 88.0,
            Border { width: 88.0, height: 88.0, {dish(recipe, 14.0)} }
            StackPanel { Grid.column: 1, margin: (14.0, 0.0, 8.0, 0.0), spacing: 6.0, vertical_alignment: VerticalAlignment::Center,
                TextBlock { text: name.clone(), font_family: fonts::heading(), font_weight: FontWeight::Bold, font_size: 16.0,
                    foreground: pal.text, text_trimming: ellipsis() }
                {facts(pal, recipe, 12.0)}
            }
        }
    };
    button()
        .content(content)
        .horizontal_content_alignment(HorizontalAlignment::Stretch)
        .corner_radius(14.0)
        .automation_properties_name(name)
        .on_click(move |_| store.go(crate::store::Route::Recipe(id)))
        .into()
}

/// A section title with an optional action on the right.
pub fn section(pal: Palette, title: &str, action: Option<(&str, Rc<dyn Fn()>)>) -> Element {
    let title = title.to_string();
    rsx! {
        Grid { column_definitions: [star(1.0), auto()], margin: (0.0, 8.0, 0.0, 4.0),
            {heading(title, 20.0, pal.text)}
            if let Some((text, on)) = action {
                Border { Grid.column: 1, {button_el(pal, Kind::Quiet, text, None, true, move || on()).padding((8.0, 4.0)).min_height(32.0)} }
            }
        }
    }
}

/// A message for an empty list.
pub fn empty_state(pal: Palette, glyph: Icon, title: &str, text: &str) -> Element {
    let (title, text) = (title.to_string(), text.to_string());
    rsx! {
        StackPanel { spacing: 10.0, margin: (24.0, 48.0), horizontal_alignment: HorizontalAlignment::Center, max_width: 360.0,
            Border { width: 72.0, height: 72.0, corner_radius: 36.0, background: pal.primary_soft, horizontal_alignment: HorizontalAlignment::Center,
                Border { horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center, {icon(glyph, 32.0, pal.primary)} }
            }
            TextBlock { text: title, font_family: fonts::heading(), font_weight: FontWeight::Bold, font_size: 20.0, foreground: pal.text,
                horizontal_alignment: HorizontalAlignment::Center, text_alignment: ferroui_base::media::TextAlignment::Center }
            TextBlock { text, font_family: fonts::body(), font_size: 15.0, foreground: pal.muted, text_wrapping: TextWrapping::Wrap,
                text_alignment: ferroui_base::media::TextAlignment::Center }
        }
    }
}

/// A row of tabs drawn as an underline bar.
pub fn tab_bar<T: Copy + PartialEq + 'static>(pal: Palette, items: &[(T, String)], current: T, on: impl Fn(T) + Clone + 'static) -> Element {
    let tabs: Vec<Element> = items
        .iter()
        .map(|(value, text)| {
            let value = *value;
            let selected = value == current;
            let on = on.clone();
            let text = text.clone();
            let tab_name: String = text
                .split(|c: char| !c.is_alphabetic())
                .filter(|w| !w.is_empty())
                .map(|w| w[..1].to_uppercase() + &w[1..])
                .collect();
            button()
                .name(format!("Tab{tab_name}"))
                .content(
                    stack_panel().spacing(6.0).child(label(text.clone(), 15.0, if selected { pal.primary } else { pal.muted }, FontWeight::SemiBold))
                        .child(border().height(3.0).corner_radius(2.0).background(if selected { pal.primary } else { Color::from_argb(0, 0, 0, 0) })),
                )
                .padding((14.0, 8.0, 14.0, 0.0))
                .automation_properties_name(text)
                .on_click(move |_| on(value))
                .into()
        })
        .collect();
    let tabs = keyed(tabs);
    rsx! {
        StackPanel { spacing: 0.0,
            StackPanel { orientation: Orientation::Horizontal, {tabs} }
            Border { height: 1.0, background: pal.border }
        }
    }
}

/// Gives each element of a list built once a key by position, unless it has one.
pub fn keyed(items: Vec<Element>) -> Vec<Element> {
    items
        .into_iter()
        .enumerate()
        .map(|(i, e)| if e.key().is_some() { e } else { ferroui_view::element::with_key(e, ferroui_view::Key::from(i)) })
        .collect()
}
