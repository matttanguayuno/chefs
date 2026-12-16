//! Favorites (All Recipes and My Cookbooks), a cookbook's page, and the cookbook editor.

use crate::icons::{icon, Icon};
use crate::model::{page, page_count, Cookbook};
use crate::pages::search::card_grid;
use crate::pages::{columns, main::header_actions, scroll, top_bar};
use crate::store::{use_store, Route, Sheet, Store};
use crate::ui::{self, Kind};
use ferroui_base::layout::{HorizontalAlignment, Orientation, VerticalAlignment};
use ferroui_base::media::FontWeight;
use ferroui_view::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Part {
    Recipes,
    Cookbooks,
}

/// Up to four pictures of a cookbook's recipes, in a square.
fn mosaic(store: Store, book: &Cookbook, size: f64) -> Element {
    let pal = store.pal();
    let tiles: Vec<Element> = (0..4)
        .map(|i| match book.recipes.get(i) {
            Some(id) => ui::dish(store.catalogue.recipe(*id), 0.0),
            None => rsx! { Border { background: pal.sunken } },
        })
        .collect();
    let tiles = crate::ui::keyed(tiles);
    rsx! {
        Border { width: size, height: size, corner_radius: 16.0, clip_to_bounds: true,
            UniformGrid { columns: 2, rows: 2, {tiles} }
        }
    }
}

fn cookbook_card(store: Store, book: &Cookbook) -> Element {
    let pal = store.pal();
    let id = book.id;
    let n = book.recipes.len();
    let name = book.name.clone();
    let content = rsx! {
        StackPanel { spacing: 10.0, margin: 12.0,
            {mosaic(store, book, 156.0)}
            {ui::label(name.clone(), 16.0, pal.text, FontWeight::Bold)}
            {ui::label(if n == 1 { "1 recipe".into() } else { format!("{n} recipes") }, 13.0, pal.muted, FontWeight::Normal)}
        }
    };
    button()
        .name(format!("Cookbook{id}"))
        .content(ui::card(pal, content))
        .corner_radius(18.0)
        .automation_properties_name(name)
        .on_click(move |_| store.go(Route::Cookbook(id)))
        .into()
}

#[component(rerender)]
pub fn FavoritesTab() -> Element {
    let store = use_store();
    let pal = store.pal();
    let part = use_signal(|| Part::Recipes);
    let current = part.get();
    let narrow = store.narrow();
    let pad = if narrow { 16.0 } else { 32.0 };
    let width = store.width.get() - if narrow { 32.0 } else { 184.0 };
    let favs = store.favourites.get();
    let books = store.cookbooks.get();
    let body = match current {
        Part::Recipes if favs.is_empty() => ui::empty_state(pal, Icon::Heart, "No favourites yet", "Tap the heart on any recipe to keep it here."),
        Part::Recipes => rsx! { Border { margin: (-7.0, 0.0), {card_grid(store, &favs, columns(width, 260.0), 140.0)} } },
        Part::Cookbooks => {
            let cards: Vec<Element> = books.iter().map(|b| cookbook_card(store, b)).collect();
            let cards = crate::ui::keyed(cards);
            let new = ui::button_el(pal, Kind::Primary, "New cookbook", Some(Icon::Plus), true, move || store.open(Sheet::CookbookEditor(None)))
                .name("NewCookbook")
                .horizontal_alignment(HorizontalAlignment::Left);
            if cards.is_empty() {
                rsx! { StackPanel { {ui::empty_state(pal, Icon::Book, "No cookbooks yet", "Group your favourites into cookbooks: weeknights, baking day, anything.")}
                    Border { horizontal_alignment: HorizontalAlignment::Center, {new} } } }
            } else {
                rsx! { StackPanel { spacing: 14.0, {new} WrapPanel { name: "Cookbooks", item_spacing: 14.0, line_spacing: 14.0, {cards} } } }
            }
        }
    };
    let parts = [(Part::Recipes, format!("All recipes ({})", favs.len())), (Part::Cookbooks, format!("My cookbooks ({})", books.len()))];
    rsx! {
        Grid { row_definitions: [auto(), auto(), star(1.0)],
            {top_bar(store, "Favorites", header_actions(store))}
            Border { Grid.row: 1, margin: (pad, 4.0, pad, 12.0), {ui::tab_bar(pal, &parts, current, move |p| part.set(p))} }
            Border { Grid.row: 2, {scroll(rsx! { Border { margin: (pad, 0.0, pad, 32.0), {body} } })} }
        }
    }
}

#[component(rerender)]
pub fn CookbookPage(id: u32) -> Element {
    let store = use_store();
    let pal = store.pal();
    let Some(book) = store.cookbook(id) else {
        return rsx! { StackPanel { {top_bar(store, "Cookbook", vec![])} {ui::empty_state(pal, Icon::Book, "This cookbook is gone", "It may have been deleted.")} } };
    };
    let narrow = store.narrow();
    let pad = if narrow { 16.0 } else { 32.0 };
    let width = store.width.get() - 2.0 * pad;
    let edit = ui::button_el(pal, Kind::Secondary, "Edit", Some(Icon::Edit), true, move || store.open(Sheet::CookbookEditor(Some(id))))
        .name("EditCookbook")
        .min_height(40.0)
        .padding((14.0, 6.0))
        .into();
    let n = book.recipes.len();
    let body = if book.recipes.is_empty() {
        ui::empty_state(pal, Icon::Book, "Nothing in here", "Edit the cookbook to add some of your favourites.")
    } else {
        rsx! { Border { margin: (-7.0, 0.0), {card_grid(store, &book.recipes, columns(width, 260.0), 140.0)} } }
    };
    rsx! {
        Grid { row_definitions: [auto(), star(1.0)],
            {top_bar(store, &book.name, vec![edit])}
            Border { Grid.row: 1, {scroll(rsx! { StackPanel { margin: (pad, 4.0, pad, 32.0), spacing: 12.0,
                {ui::label(if n == 1 { "1 recipe".into() } else { format!("{n} recipes") }, 14.0, pal.muted, FontWeight::Medium)}
                {body} } })} }
        }
    }
}

/// The editor: a name and a multi-select of favourited recipes, paged by 20.
#[component(rerender)]
pub fn CookbookEditor(id: Option<u32>) -> Element {
    let store = use_store();
    let pal = store.pal();
    let existing = id.and_then(|id| store.cookbook(id));
    let name = use_signal(|| existing.as_ref().map(|b| b.name.clone()).unwrap_or_default());
    let chosen = use_signal(|| existing.as_ref().map(|b| b.recipes.clone()).unwrap_or_default());
    let page_no = use_signal(|| 0usize);
    let favs = store.favourites.get();
    let pages = page_count(favs.len());
    let p = page_no.get().min(pages - 1);
    let picked = chosen.get();
    let rows: Vec<Element> = page(&favs, p)
        .into_iter()
        .map(|rid| {
            let r = store.catalogue.recipe(rid);
            let on = picked.contains(&rid);
            let content = rsx! {
                Grid { column_definitions: [px(56.0), star(1.0), auto()],
                    Border { width: 56.0, height: 56.0, {ui::dish(r, 12.0)} }
                    StackPanel { Grid.column: 1, margin: (12.0, 0.0), vertical_alignment: VerticalAlignment::Center, spacing: 2.0,
                        {ui::label(r.name.clone(), 15.0, pal.text, FontWeight::SemiBold)}
                        {ui::label(store.catalogue.category(r.category).name.clone(), 12.0, pal.muted, FontWeight::Normal)}
                    }
                    Border { Grid.column: 2, width: 26.0, height: 26.0, corner_radius: 8.0, vertical_alignment: VerticalAlignment::Center,
                        background: if on { pal.primary } else { pal.surface }, border_brush: if on { pal.primary } else { pal.border }, border_thickness: 2.0,
                        Border { horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center,
                            {if on { icon(Icon::Check, 16.0, pal.on_primary) } else { Element::Empty }} }
                    }
                }
            };
            button()
                .name(format!("Pick{rid}"))
                .content(content)
                .horizontal_content_alignment(HorizontalAlignment::Stretch)
                .padding(6.0)
                .corner_radius(12.0)
                .background(if on { pal.primary_soft } else { ferroui_base::media::Color::from_argb(0, 0, 0, 0) })
                .automation_properties_name(format!("{}{}", r.name, if on { ", selected" } else { "" }))
                .on_click(move |_| chosen.update(|c| if let Some(i) = c.iter().position(|x| *x == rid) { c.remove(i); } else { c.push(rid); }))
                .into()
        })
        .collect();
    let rows = crate::ui::keyed(rows);
    let list = if favs.is_empty() {
        ui::empty_state(pal, Icon::Heart, "No favourites to add", "Cookbooks are made from favourites. Heart a few recipes first.")
    } else {
        rsx! { StackPanel { name: "Picker", spacing: 2.0, {rows} } }
    };
    let title = if existing.is_some() { "Edit cookbook" } else { "New cookbook" };
    rsx! {
        Grid { row_definitions: [auto(), auto(), star(1.0), auto(), auto()],
            {crate::pages::settings::sheet_header(store, title)}
            StackPanel { Grid.row: 1, margin: (24.0, 0.0, 24.0, 8.0), spacing: 12.0,
                {crate::pages::login::field(store, "CookbookName", "Name", name, false)}
                Grid { column_definitions: [star(1.0), auto()],
                    {ui::label("Recipes from your favourites", 14.0, pal.text, FontWeight::Bold)}
                    Border { Grid.column: 1, {ui::label(format!("{} selected", picked.len()), 13.0, pal.muted, FontWeight::Medium)} }
                }
            }
            Border { Grid.row: 2, {scroll(rsx! { Border { margin: (18.0, 0.0), {list} } })} }
            if pages > 1 {
                StackPanel { Grid.row: 3, orientation: Orientation::Horizontal, spacing: 8.0, horizontal_alignment: HorizontalAlignment::Center, margin: 8.0,
                    {ui::icon_button(pal, Icon::Back, "Previous page", move || page_no.update(|p| *p = p.saturating_sub(1))).is_enabled(p > 0)}
                    {ui::label(format!("Page {} of {}", p + 1, pages), 14.0, pal.muted, FontWeight::Medium)}
                    {ui::icon_button(pal, Icon::Forward, "Next page", move || page_no.update(|q| *q = (*q + 1).min(pages - 1))).is_enabled(p + 1 < pages)}
                }
            }
            Grid { Grid.row: 4, column_definitions: [star(1.0), star(1.0)], margin: 20.0,
                {ui::button_el(pal, Kind::Secondary, "Cancel", None, true, move || store.close_sheet()).name("CancelCookbook")
                    .horizontal_alignment(HorizontalAlignment::Stretch).margin((0.0, 0.0, 6.0, 0.0))}
                Border { Grid.column: 1, margin: (6.0, 0.0, 0.0, 0.0),
                    {ui::button_el(pal, Kind::Primary, "Save", None, true, move || {
                        store.save_cookbook(id, &name.get_untracked(), chosen.get_untracked());
                    }).name("SaveCookbook").horizontal_alignment(HorizontalAlignment::Stretch)}
                }
            }
        }
    }
}

