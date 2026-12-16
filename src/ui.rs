//! The building blocks of every screen, drawn to Uno Material's measurements: the type ramp,
//! the Chefs button styles, chips, the navigation bar, tab bars, cards, pictures and empty
//! states.

use crate::icons::{glyph, icon, Icon};
use crate::images;
use crate::model::Recipe;
use crate::store::{Route, Store};
use crate::theme::{alpha, Palette};
use ferroui_base::input::{Cursor, InputElement, StandardCursorType};
use ferroui_base::layout::{HorizontalAlignment, Orientation, VerticalAlignment};
use ferroui_base::media::{Color, FontFamily, FontWeight, IImage, Stretch, TextAlignment, TextTrimming, TextWrapping};
use ferroui_base::styling::ControlTheme;
use ferroui_base::{CornerRadius, Ref, Visual};
use ferroui_controls::presenters::ContentPresenter;
use ferroui_controls::primitives::TemplatedControl;
use ferroui_controls::{Border, Button, ContentControl, Decorator, TextBlock};
use ferroui_view::prelude::*;
use std::rc::Rc;

// --- type -----------------------------------------------------------------------------------

/// Roboto, as Uno Material uses it (embedded by the Material theme).
pub fn roboto() -> FontFamily {
    FontFamily::parse("fonts:MaterialRoboto#Roboto, Roboto").expect("font family")
}

/// Uno Material's type styles as the running Uno Chefs shows them. Its MaterialFontsOverride.xaml
/// asks for TitleLarge SemiBold and TitleMedium 18 Normal, but only the size takes effect (the
/// weights are given as strings): the original draws titles regular and TitleMedium 18 medium.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    HeadlineLarge,
    HeadlineSmall,
    TitleLarge,
    TitleMedium,
    TitleSmall,
    BodyLarge,
    BodyMedium,
    BodySmall,
    LabelLarge,
    LabelMedium,
    LabelSmall,
    CaptionLarge,
    CaptionMedium,
    CaptionSmall,
}

impl Type {
    fn metrics(self) -> (f64, f64, FontWeight) {
        use FontWeight as W;
        match self {
            Type::HeadlineLarge => (32.0, 40.0, W::Normal),
            Type::HeadlineSmall => (24.0, 32.0, W::Normal),
            Type::TitleLarge => (22.0, 28.0, W::Normal),
            Type::TitleMedium => (18.0, 24.0, W::Medium),
            Type::TitleSmall => (14.0, 20.0, W::Medium),
            Type::BodyLarge => (16.0, 24.0, W::Normal),
            Type::BodyMedium => (14.0, 20.0, W::Normal),
            Type::BodySmall => (12.0, 16.0, W::Normal),
            Type::LabelLarge => (14.0, 20.0, W::Medium),
            Type::LabelMedium => (12.0, 16.0, W::Medium),
            Type::LabelSmall => (11.0, 16.0, W::Medium),
            Type::CaptionLarge => (14.0, 20.0, W::Normal),
            Type::CaptionMedium => (12.0, 16.0, W::Normal),
            Type::CaptionSmall => (10.0, 14.0, W::Normal),
        }
    }
}

/// Wrapping text in a type style.
pub fn text(content: impl Into<String>, style: Type, color: Color) -> El<TextBlock> {
    // The original sets Material line heights, but its desktop renderer draws text at the font's
    // own line height, which is what the screenshots show; so the line height is left unset.
    let (size, _line, weight) = style.metrics();
    text_block()
        .text(content.into())
        .font_family(roboto())
        .font_size(size)
        .font_weight(weight)
        .foreground(color)
        .text_wrapping(TextWrapping::Wrap)
}

/// One line, cut with an ellipsis.
pub fn line(content: impl Into<String>, style: Type, color: Color) -> El<TextBlock> {
    text(content, style, color).text_wrapping(TextWrapping::NoWrap).text_trimming(<dyn TextTrimming>::character_ellipsis())
}

/// Centred wrapping text, for empty states and the welcome pages.
pub fn centered(content: impl Into<String>, style: Type, color: Color) -> El<TextBlock> {
    text(content, style, color).text_alignment(TextAlignment::Center).horizontal_alignment(HorizontalAlignment::Stretch)
}

// --- buttons --------------------------------------------------------------------------------

/// One theme for every `Button`: a border with the button's background, corners and padding.
/// Hover, press and disabled are styled once here; each Chefs style sets its own colours.
pub fn button_theme() -> Ref<ControlTheme> {
    use ferroui_base::{FerroLocator, LocatorExtensions};
    // The hand cursor needs the platform's cursor factory, which tests do not have.
    let has_cursors = FerroLocator::current().get_service::<dyn ferroui_base::platform::ICursorFactory>().is_some();
    let theme = control_theme::<Button>();
    let theme = if has_cursors { theme.set(InputElement::cursor_property(), Some(Cursor::new(StandardCursorType::Hand))) } else { theme };
    theme
        .set(TemplatedControl::background_property(), Color::from_argb(0, 0, 0, 0))
        .set(TemplatedControl::padding_property(), ferroui_base::Thickness::uniform(0.0))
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
        .nested(style(nesting().pointer_over()).set(Visual::opacity_property(), 0.88))
        .nested(style(nesting().pressed()).set(Visual::opacity_property(), 0.76))
        .build()
}

thread_local! {
    static BUTTON_THEME: Ref<ControlTheme> = button_theme();
}

/// A button with Chefs' own theme set on it. The theme is also the window's implicit Button
/// theme, but on Windows the Material theme's filled Button won that lookup (a red Skip button
/// with its text lost), so every button names its theme itself.
pub fn button() -> El<Button> {
    BUTTON_THEME.with(|t| ferroui_view::prelude::button().set(ferroui_base::StyledElement::theme_property(), Some(t.clone())))
}

/// A button's label, with an icon before it when there is one.
fn label_with(icon_el: Option<Element>, content: &str, color: Color) -> Element {
    let label = line(content.to_string(), Type::LabelLarge, color).vertical_alignment(VerticalAlignment::Center);
    match icon_el {
        Some(i) => rsx! { StackPanel { orientation: Orientation::Horizontal, spacing: 8.0, {i} {label} } },
        None => label.into(),
    }
}

fn named(b: El<Button>, content: &str) -> El<Button> {
    let id: String = content.chars().filter(|c| c.is_alphanumeric()).collect();
    b.name(id).automation_properties_name(content.to_string())
}

/// ChefsPrimaryButtonStyle: filled Primary, 4 corners, 59 high. Disabled as Material draws it.
pub fn primary_button(pal: Palette, content: &str, enabled: bool, on: impl Fn() + 'static) -> El<Button> {
    let (bg, fg) = if enabled { (pal.primary, pal.on_primary) } else { (alpha(pal.on_surface, 37), alpha(pal.on_surface, 28)) };
    named(button(), content)
        .content(label_with(None, content, fg))
        .background(bg)
        .corner_radius(4.0)
        .height(59.0)
        .padding((24.0, 0.0))
        .is_enabled(enabled)
        .on_click(move |_| on())
}

/// ChefsOutlinedButtonStyle: an Outline border and Primary text.
pub fn outlined_button(pal: Palette, content: &str, enabled: bool, on: impl Fn() + 'static) -> El<Button> {
    let fg = if enabled { pal.primary } else { alpha(pal.on_surface, 28) };
    let border = if enabled { pal.outline } else { alpha(pal.on_surface, 36) };
    named(button(), content)
        .content(label_with(None, content, fg))
        .border_brush(border)
        .border_thickness(1.0)
        .corner_radius(4.0)
        .height(59.0)
        .padding((24.0, 0.0))
        .is_enabled(enabled)
        .on_click(move |_| on())
}

/// Material's TextButtonStyle: Primary text, optionally an icon, 20 corners unless told.
pub fn text_button(pal: Palette, content: &str, glyph_icon: Option<Icon>, on: impl Fn() + 'static) -> El<Button> {
    let fg = pal.primary;
    named(button(), content)
        .content(label_with(glyph_icon.map(|g| icon(g, fg)), content, fg))
        .corner_radius(20.0)
        .min_height(40.0)
        .padding((12.0, 10.0))
        .on_click(move |_| on())
}

/// ChefsSecondaryButtonStyle: a text button 60 high with square-ish corners.
pub fn secondary_button(pal: Palette, content: &str, on: impl Fn() + 'static) -> El<Button> {
    text_button(pal, content, None, on).corner_radius(4.0).height(60.0).padding((12.0, 0.0))
}

/// ChefsTonalButtonStyle: SecondaryContainer fill, with a glyph of Font Awesome.
pub fn tonal_button(pal: Palette, content: &str, brand: Icon, on: impl Fn() + 'static) -> El<Button> {
    named(button(), content)
        .content(label_with(Some(glyph(brand, 18.0, pal.on_surface)), content, pal.on_secondary_container))
        .background(pal.secondary_container)
        .corner_radius(4.0)
        .height(58.0)
        .padding((16.0, 0.0, 24.0, 0.0))
        .on_click(move |_| on())
}

/// ChefsFabButtonStyle: Primary, 4 corners, an icon and a label, raised.
pub fn fab(pal: Palette, content: &str, name: &str, fab_icon: Element, on: impl Fn() + 'static) -> Element {
    let b = named(button(), content)
        .name(name.to_string())
        .content(label_with(Some(fab_icon), content, pal.on_primary))
        .background(pal.primary)
        .corner_radius(4.0)
        .height(56.0)
        .padding((24.0, 0.0))
        .on_click(move |_| on());
    border()
        .corner_radius(4.0)
        .margin((0.0, 0.0, 24.0, 24.0))
        .horizontal_alignment(HorizontalAlignment::Right)
        .vertical_alignment(VerticalAlignment::Bottom)
        .box_shadow(shadow(0.0, 3.0, 8.0, Color::from_argb(70, 0, 0, 0)))
        .child(b)
        .into()
}

/// An icon-only button, 48 square: AppBarButtons and the like.
pub fn icon_button(content: Element, name: &str, on: impl Fn() + 'static) -> El<Button> {
    button()
        .content(content)
        .width(48.0)
        .height(48.0)
        .corner_radius(24.0)
        .name(name.to_string())
        .automation_properties_name(name.to_string())
        .on_click(move |_| on())
}

/// Uno Toolkit's MaterialChipStyle: outlined, or SecondaryContainer with a check when selected.
pub fn chip(pal: Palette, content: &str, selected: bool, on: impl Fn() + 'static) -> Element {
    let fg = if selected { pal.on_secondary_container } else { pal.on_surface_variant };
    let check = path().data(ferroui_view::path!("M4.5 9.5L7.5 12.5L13.5 6.5")).stroke(fg).stroke_thickness(2.0).width(18.0).height(18.0);
    let id: String = content.chars().filter(|c| c.is_alphanumeric()).collect();
    let body = rsx! {
        StackPanel { orientation: Orientation::Horizontal, spacing: 8.0,
            if selected { {check} }
            {line(content.to_string(), Type::LabelLarge, fg).vertical_alignment(VerticalAlignment::Center)}
        }
    };
    button()
        .name(format!("Chip{id}"))
        .automation_properties_name(content.to_string())
        .content(body)
        .background(if selected { pal.secondary_container } else { pal.surface })
        .border_brush(if selected { pal.secondary_container } else { pal.outline })
        .border_thickness(1.0)
        .corner_radius(8.0)
        .height(32.0)
        .padding((if selected { 8.0 } else { 16.0 }, 0.0, 16.0, 0.0))
        .horizontal_alignment(HorizontalAlignment::Stretch)
        .on_click(move |_| on())
        .into()
}

// --- bars -----------------------------------------------------------------------------------

/// What the navigation bar shows on its left.
pub enum NavStart {
    /// The Chefs signature logo, on the tabs' own pages.
    Logo,
    /// A back arrow and a title.
    Back(String),
    /// A close cross and a title, for the drawer's pages.
    Close(String),
}

/// Uno's ChefsNavigationBarStyle: SurfaceInverse, 64 high, title at 24, commands on the right.
pub fn nav_bar(store: Store, start: NavStart, commands: Vec<Element>) -> Element {
    let pal = store.pal();
    let fg = pal.on_surface_inverse;
    let (lead, title): (Element, Element) = match start {
        NavStart::Logo => (
            Element::Empty,
            image()
                .source(images::themed("chefsappsignature", pal.dark))
                .width(128.0)
                .height(40.0)
                .horizontal_alignment(HorizontalAlignment::Left)
                .margin((16.0, 0.0, 0.0, 0.0))
                .into(),
        ),
        NavStart::Back(t) => (icon_button(icon(Icon::ArrowBack, fg), "Back", move || store.back()).margin((8.0, 0.0, 0.0, 0.0)).into(), nav_title(t, fg)),
        NavStart::Close(t) => (icon_button(icon(Icon::Close, fg), "Close", move || store.back()).margin((4.0, 0.0, 0.0, 0.0)).into(), nav_title(t, fg)),
    };
    let commands = keyed(commands);
    rsx! {
        Grid { name: "NavigationBar", column_definitions: [auto(), star(1.0), auto()], height: 64.0, background: pal.surface_inverse,
            {lead}
            Border { Grid.column: 1, vertical_alignment: VerticalAlignment::Center, {title} }
            StackPanel { Grid.column: 2, orientation: Orientation::Horizontal, margin: (0.0, 0.0, 8.0, 0.0), {commands} }
        }
    }
}

fn nav_title(t: String, fg: Color) -> Element {
    line(t, Type::TitleLarge, fg).font_size(22.0).margin((24.0, 0.0, 16.0, 0.0)).into()
}

/// A command of the navigation bar.
pub fn command(store: Store, glyph_icon: Icon, name: &str, on: impl Fn() + 'static) -> Element {
    icon_button(crate::icons::glyph(glyph_icon, 16.0, store.pal().on_surface_inverse), name, on).into()
}

/// Uno Toolkit's TopTabBarStyle: equal tabs, Primary text and underline on the selected one.
pub fn top_tabs<T: Copy + PartialEq + 'static>(pal: Palette, items: &[(T, &str)], current: T, on: impl Fn(T) + Clone + 'static) -> Element {
    let columns: Vec<ferroui_view::GridLength> = items.iter().map(|_| star(1.0)).collect();
    let tabs: Vec<Element> = items
        .iter()
        .enumerate()
        .map(|(i, (value, content))| {
            let value = *value;
            let selected = value == current;
            let on = on.clone();
            let fg = if selected { pal.primary } else { pal.on_surface_medium() };
            let id: String = content.chars().filter(|c| c.is_alphanumeric()).collect();
            let body = rsx! {
                Grid { row_definitions: [star(1.0), px(2.0)],
                    {line(content.to_string(), Type::TitleSmall, fg).horizontal_alignment(HorizontalAlignment::Center)
                        .vertical_alignment(VerticalAlignment::Center)}
                    Border { Grid.row: 1, background: if selected { pal.primary } else { pal.transparent() } }
                }
            };
            button()
                .name(format!("Tab{id}"))
                .automation_properties_name(content.to_string())
                .content(body)
                .height(48.0)
                .horizontal_alignment(HorizontalAlignment::Stretch)
                .horizontal_content_alignment(HorizontalAlignment::Stretch)
                .vertical_content_alignment(VerticalAlignment::Stretch)
                .set(Grid::column_property(), i as i32)
                .on_click(move |_| on(value))
                .into()
        })
        .collect();
    let tabs = keyed(tabs);
    rsx! { Grid { column_definitions: columns, {tabs} } }
}

/// An item of Material's bottom navigation bar or rail: the icon in a pill, the label below.
pub fn nav_item(pal: Palette, glyph_icon: Icon, content: &str, selected: bool, on: impl Fn() + 'static) -> El<Button> {
    let fg = if selected { pal.on_secondary_container } else { pal.on_surface_variant };
    let body = rsx! {
        StackPanel { spacing: 4.0,
            Border { width: 64.0, height: 32.0, corner_radius: 16.0, horizontal_alignment: HorizontalAlignment::Center,
                background: if selected { pal.secondary_container } else { pal.transparent() },
                {crate::icons::glyph(glyph_icon, 28.0, if selected { pal.on_secondary_container } else { pal.on_surface_variant })}
            }
            {line(content.to_string(), Type::LabelMedium, if selected { pal.on_surface } else { fg })
                .font_weight(FontWeight::Normal)
                .horizontal_alignment(HorizontalAlignment::Center)}
        }
    };
    button().name(format!("Tab{content}")).automation_properties_name(content.to_string()).content(body).on_click(move |_| on())
}

// --- surfaces and pictures ------------------------------------------------------------------

/// A picture that fills its box, cut to its corners.
pub fn picture(source: Option<Rc<dyn IImage>>, corner: CornerRadius) -> El<Border> {
    border().corner_radius(corner).clip_to_bounds(true).child(image().source(source).stretch(Stretch::UniformToFill))
}

pub fn recipe_picture(recipe: &Recipe, corner: CornerRadius) -> El<Border> {
    picture(images::recipe(&recipe.image), corner)
}

/// WinUI's PersonPicture: the photo in a circle.
pub fn person_picture(stem: &str, size: f64) -> El<Border> {
    picture(images::profile(stem), CornerRadius::uniform(size / 2.0)).width(size).height(size)
}

/// A themed illustration at a fixed size: an empty box, a bell, the success tick.
pub fn illustration(store: Store, stem: &str, width: f64, height: f64) -> Element {
    image()
        .source(images::themed(stem, store.pal().dark))
        .width(width)
        .height(height)
        .stretch(Stretch::Uniform)
        .horizontal_alignment(HorizontalAlignment::Center)
        .into()
}

/// The logo with the hat, 160 by 90: welcome, login and register.
pub fn logo_with_icon(store: Store) -> Element {
    image()
        .source(images::themed("chefslogo", store.pal().dark))
        .width(160.0)
        .height(90.0)
        .stretch(Stretch::Uniform)
        .horizontal_alignment(HorizontalAlignment::Center)
        .into()
}

/// A horizontal rule.
pub fn divider(pal: Palette) -> Element {
    border().height(1.0).background(pal.outline_variant).into()
}

/// Uno's RecipeTemplate: a filled card with a 144-high picture, the name and TimeCal.
pub fn recipe_card(store: Store, recipe: &Recipe) -> Element {
    let pal = store.pal();
    let id = recipe.id;
    let body = rsx! {
        StackPanel {
            Border { height: 144.0, {recipe_picture(recipe, CornerRadius::uniform(0.0))} }
            StackPanel { margin: 16.0,
                {text(recipe.name.clone(), Type::TitleSmall, pal.on_surface)}
                {text(recipe.time_cal(), Type::CaptionMedium, pal.on_surface_medium())}
            }
        }
    };
    card_button(pal, body, &recipe.name, format!("Card{id}"), move || store.go(Route::Recipe(id)))
}

/// A clickable filled card (Surface, 4 corners): Uno's FilledCardContentControlStyle.
pub fn card_button(pal: Palette, body: Element, label: &str, name: String, on: impl Fn() + 'static) -> Element {
    button()
        .name(name)
        .automation_properties_name(label.to_string())
        .content(border().background(pal.surface).corner_radius(4.0).clip_to_bounds(true).child(body))
        .corner_radius(4.0)
        .horizontal_content_alignment(HorizontalAlignment::Stretch)
        .vertical_content_alignment(VerticalAlignment::Stretch)
        .on_click(move |_| on())
        .into()
}

/// The heart of a card: outline, or filled Primary for a favourite.
pub fn heart_button(store: Store, id: u32, color: Color) -> Element {
    let pal = store.pal();
    let fav = store.is_favourite(id);
    let content = if fav { icon(Icon::HeartFilled, pal.primary) } else { icon(Icon::Heart, color) };
    icon_button(content, &format!("Favorite{id}"), move || store.toggle_favourite(id))
        .automation_properties_name(if fav { "Remove from favorites" } else { "Add to favorites" })
        .into()
}

/// Uno's UniformGridLayout: as many columns of at least `min` as fit, up to `max`, stretched.
pub fn grid(items: Vec<Element>, available: f64, min: f64, max: usize, spacing: f64) -> Element {
    let columns = (((available + spacing) / (min + spacing)).floor() as usize).clamp(1, max.max(1));
    let items: Vec<Element> = items.into_iter().map(|e| border().margin(spacing / 2.0).child(e).into()).collect();
    let items = keyed(items);
    rsx! {
        Border { margin: -spacing / 2.0, vertical_alignment: VerticalAlignment::Top,
            UniformGrid { columns: columns as i32, {items} }
        }
    }
}

/// An empty list's message: picture, title, text, and an optional action.
pub fn empty_state(store: Store, picture_stem: &str, size: (f64, f64), title: &str, body: &str, action: Option<Element>) -> Element {
    let pal = store.pal();
    rsx! {
        StackPanel { spacing: 24.0, margin: (32.0, 0.0), vertical_alignment: VerticalAlignment::Center,
            {illustration(store, picture_stem, size.0, size.1)}
            {centered(title.to_string(), Type::TitleLarge, pal.on_surface)}
            if !body.is_empty() { {centered(body.to_string(), Type::TitleMedium, pal.on_surface)} }
            if let Some(a) = action { Border { horizontal_alignment: HorizontalAlignment::Center, {a} } }
        }
    }
}

/// Uno's PipsPager: an 8 px dot per page, 12 px apart, Primary on the current one. With `on`,
/// each dot is a button "Page N" that goes to its page.
pub fn pips(pal: Palette, count: usize, current: usize, on: Option<Rc<dyn Fn(usize)>>) -> Element {
    let dots: Vec<Element> = (0..count)
        .map(|i| {
            let dot = border()
                .width(8.0)
                .height(8.0)
                .corner_radius(4.0)
                .vertical_alignment(VerticalAlignment::Center)
                .background(if i == current { pal.primary } else { alpha(pal.primary, 70) });
            match &on {
                Some(go) => {
                    let go = go.clone();
                    button()
                        .name(format!("Page{}", i + 1))
                        .automation_properties_name(format!("Page {}", i + 1))
                        .content(dot)
                        .width(12.0)
                        .height(12.0)
                        .on_click(move |_| go(i))
                        .into()
                }
                None => border().width(12.0).height(12.0).child(dot).into(),
            }
        })
        .collect();
    let dots = keyed(dots);
    rsx! { StackPanel { name: "Pips", orientation: Orientation::Horizontal, horizontal_alignment: HorizontalAlignment::Center, height: 12.0, {dots} } }
}

/// Gives each element of a list built once a key by position, unless it has one.
pub fn keyed(items: Vec<Element>) -> Vec<Element> {
    items
        .into_iter()
        .enumerate()
        .map(|(i, e)| if e.key().is_some() { e } else { ferroui_view::element::with_key(e, ferroui_view::Key::from(i)) })
        .collect()
}

/// Uno's ChefsPrimaryTextBoxStyle: Material's outlined text box (OutlineVariant border, 4
/// corners) with an icon inside on the left.
pub fn text_field(pal: Palette, value: Signal<String>, placeholder: &str, leading: Option<(Icon, Color)>) -> El<ferroui_controls::TextBox> {
    use ferroui_base::StyledElement;
    use ferroui_themes_material::keys;
    let field = text_box()
        .static_resource(StyledElement::theme_property(), keys::MaterialOutlinedTextField)
        .text(value.two_way())
        .placeholder_text(placeholder.to_string())
        .font_family(roboto())
        .font_size(14.0)
        .letter_spacing(0.0)
        .foreground(pal.on_surface)
        .placeholder_foreground(pal.on_surface_medium())
        .border_brush(pal.outline_variant)
        .border_thickness(1.0)
        .corner_radius(4.0)
        .min_height(56.0)
        .vertical_content_alignment(VerticalAlignment::Center)
        .name(placeholder.chars().filter(|c| c.is_alphanumeric()).collect::<String>())
        .automation_properties_name(placeholder.to_string());
    match leading {
        Some((i, c)) => field.inner_left_content(border().margin((21.0, 0.0, 5.0, 0.0)).vertical_alignment(VerticalAlignment::Center).child(icon(i, c))),
        None => field,
    }
}

/// A geometry from path markup built at run time (the donut's arcs).
pub fn geometry(markup: &str) -> Ref<ferroui_base::media::Geometry> {
    let commands = ferroui_base::media::PathCommand::record(markup).unwrap_or_default();
    ferroui_base::media::Geometry::from_commands(&commands)
}
