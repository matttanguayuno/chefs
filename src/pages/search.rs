//! Search: live search on recipe or category name, filters, result count, history,
//! recommended and from-chefs picks, and an empty state.

use crate::fonts;
use crate::icons::{icon, Icon};
use crate::model::{serves_label, HISTORY_SHOWN};
use crate::pages::{columns, main::header_actions, scroll, top_bar};
use crate::store::{use_store, Sheet, Store};
use crate::ui::{self, Kind};
use ferroui_base::layout::{HorizontalAlignment, VerticalAlignment};
use ferroui_base::media::FontWeight;
use ferroui_view::prelude::*;

/// Recipes in rows of `cols` equal columns.
pub fn card_grid(store: Store, ids: &[u32], cols: usize, picture: f64) -> Element {
    let c = store.catalogue;
    let cards: Vec<Element> = ids.iter().map(|id| ui::recipe_card(store, c.recipe(*id), None, picture)).collect();
    let cards = crate::ui::keyed(cards);
    rsx! {
        UniformGrid { columns: cols as i32, {ui::keyed(cards.into_iter().map(|e| rsx! { Border { margin: 7.0, {e} } }).collect())} }
    }
}

/// The chips that show which filters are set; a click opens Filters.
fn active_filters(store: Store) -> Vec<Element> {
    let pal = store.pal();
    let f = store.filter.get();
    let mut out = Vec::new();
    let mut add = |text: String| out.push(ui::chip(pal, text, true, move || store.open(Sheet::Filters)));
    if let Some(g) = f.group {
        add(g.label().into());
    }
    if let Some(c) = f.category {
        add(store.catalogue.category(c).name.clone());
    }
    if let Some(t) = f.time {
        add(t.label());
    }
    if let Some(d) = f.difficulty {
        add(d.label().into());
    }
    if let Some(s) = f.serves {
        add(format!("Serves {}", serves_label(s)));
    }
    ui::keyed(out)
}

#[component(rerender)]
pub fn SearchTab() -> Element {
    let store = use_store();
    let pal = store.pal();
    let term = store.term.get();
    let filter = store.filter.get();
    let narrow = store.narrow();
    let width = store.width.get() - if narrow { 32.0 } else { 120.0 + 64.0 };
    let cols = columns(width, 260.0);
    let searching = !term.trim().is_empty() || !filter.is_empty();
    let draft = use_signal(|| term.clone());
    // The box writes the store's term as the user types; the store records the history.
    use_effect(move || {
        let text = draft.get();
        if untrack(|| store.term.get()) != text {
            store.set_term(text);
        }
    });
    // And follows the term when something else sets it.
    use_effect(move || {
        let term = store.term.get();
        if untrack(|| draft.get()) != term {
            draft.set(term);
        }
    });
    let pad = if narrow { 16.0 } else { 32.0 };
    let filter_count = filter.count();
    let search_box = rsx! {
        Grid { column_definitions: [star(1.0), auto()],
            TextBox { name: "SearchBox", text: draft.two_way(), placeholder_text: "Search recipes or categories", font_family: fonts::body(),
                font_size: 16.0, min_height: 48.0, padding: (16.0, 12.0), corner_radius: 24.0, automation_properties_name: "Search" }
            Grid { Grid.column: 1, margin: (8.0, 0.0, 0.0, 0.0),
                {button().name("OpenFilters").content(icon(Icon::Filter, 22.0, if filter_count > 0 { pal.on_primary } else { pal.text }))
                    .width(48.0).height(48.0).corner_radius(24.0)
                    .background(if filter_count > 0 { pal.primary } else { pal.surface }).border_brush(pal.border).border_thickness(1.0)
                    .automation_properties_name("Filters").tool_tip_tip("Filters")
                    .on_click(move |_| store.open(Sheet::Filters))}
                if filter_count > 0 {
                    Border { min_width: 18.0, height: 18.0, corner_radius: 9.0, background: pal.accent, is_hit_test_visible: false,
                        horizontal_alignment: HorizontalAlignment::Right, vertical_alignment: VerticalAlignment::Top, margin: (0.0, -4.0, -4.0, 0.0),
                        TextBlock { text: filter_count.to_string(), font_size: 11.0, font_weight: FontWeight::Bold, foreground: pal.on_accent,
                            font_family: fonts::body(), horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center }
                    }
                }
            }
        }
    };
    let body = if searching {
        let results = store.results();
        let count = results.len();
        let chips = active_filters(store);
        let list = if results.is_empty() {
            ui::empty_state(pal, Icon::Search, "Nothing matches", "Try fewer words, or clear the filters to see more recipes.")
        } else {
            card_grid(store, &results, cols, 140.0)
        };
        rsx! {
            StackPanel { spacing: 12.0,
                Grid { column_definitions: [star(1.0), auto()],
                    TextBlock { name: "ResultCount", text: if count == 1 { "1 recipe".to_string() } else { format!("{count} recipes") },
                        font_family: fonts::heading(), font_weight: FontWeight::Bold, font_size: 18.0, foreground: pal.text,
                        vertical_alignment: VerticalAlignment::Center }
                    if !filter.is_empty() {
                        Border { Grid.column: 1,
                            {ui::button_el(pal, Kind::Quiet, "Clear filters", Some(Icon::Close), true, move || store.filter.set(Default::default()))
                                .name("ClearFilters").min_height(36.0).padding((10.0, 6.0))} }
                    }
                }
                if !chips.is_empty() {
                    WrapPanel { item_spacing: 8.0, line_spacing: 8.0, {chips} }
                }
                Border { margin: (-7.0, 0.0), {list} }
            }
        }
    } else {
        let history: Vec<String> = store.history.with(|h| h.iter().take(HISTORY_SHOWN).cloned().collect());
        let history_rows: Vec<Element> = history
            .into_iter()
            .enumerate()
            .map(|(i, h)| {
                let text = h.clone();
                button()
                    .name(format!("History{i}"))
                    .content(rsx! { Grid { column_definitions: [auto(), star(1.0), auto()],
                        {icon(Icon::Clock, 18.0, pal.muted)}
                        Border { Grid.column: 1, margin: (12.0, 0.0), {ui::label(h.clone(), 15.0, pal.text, FontWeight::Normal)} }
                        Border { Grid.column: 2, {icon(Icon::Forward, 16.0, pal.muted)} }
                    } })
                    .horizontal_content_alignment(HorizontalAlignment::Stretch)
                    .padding((8.0, 10.0))
                    .corner_radius(10.0)
                    .automation_properties_name(format!("Search again for {h}"))
                    .on_click(move |_| draft.set(text.clone()))
                    .into()
            })
            .collect();
        let history_rows = crate::ui::keyed(history_rows);
        let has_history = !history_rows.is_empty();
        let recommended = store.recommended.get();
        let chefs = store.from_chefs.get();
        rsx! {
            StackPanel { spacing: 10.0,
                if has_history {
                    {ui::section(pal, "Recent searches", None)}
                    StackPanel { name: "History", {history_rows} }
                }
                {ui::section(pal, "Recommended", None)}
                Border { name: "Recommended", margin: (-7.0, 0.0), {card_grid(store, &recommended, cols.max(2), 120.0)} }
                {ui::section(pal, "From popular cooks", None)}
                Border { name: "FromChefs", margin: (-7.0, 0.0), {card_grid(store, &chefs, cols.max(2), 120.0)} }
            }
        }
    };
    rsx! {
        Grid { row_definitions: [auto(), auto(), star(1.0)],
            {top_bar(store, "Search", header_actions(store))}
            Border { Grid.row: 1, margin: (pad, 8.0, pad, 12.0), {search_box} }
            Border { Grid.row: 2, {scroll(rsx! { Border { margin: (pad, 0.0, pad, 32.0), {body} } })} }
        }
    }
}

