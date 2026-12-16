//! Filters: group, category, time, skill and serves, each single-or-none, with Reset and Apply.

use crate::model::{serves_label, Difficulty, Group, SearchFilter, TimeLimit, SERVES_MAX};
use crate::pages::scroll;
use crate::store::use_store;
use crate::ui::{self, Kind};
use ferroui_base::layout::HorizontalAlignment;
use ferroui_view::prelude::*;

/// A titled group of chips; pressing the selected chip clears the choice.
fn group<T: Copy + PartialEq + 'static>(
    pal: crate::theme::Palette,
    title: &str,
    options: Vec<(T, String)>,
    current: Option<T>,
    set: impl Fn(Option<T>) + Clone + 'static,
) -> Element {
    let chips: Vec<Element> = options
        .into_iter()
        .map(|(value, text)| {
            let set = set.clone();
            let selected = current == Some(value);
            ui::chip(pal, text, selected, move || set(if selected { None } else { Some(value) }))
        })
        .collect();
    let chips = crate::ui::keyed(chips);
    rsx! {
        StackPanel { spacing: 10.0,
            {ui::label(title.to_string(), 15.0, pal.text, ferroui_base::media::FontWeight::Bold)}
            WrapPanel { item_spacing: 8.0, line_spacing: 8.0, {chips} }
        }
    }
}

#[component(rerender)]
pub fn Filters() -> Element {
    let store = use_store();
    let pal = store.pal();
    let draft = use_signal(|| store.filter.get_untracked());
    let f = draft.get();
    let c = store.catalogue;
    let body = rsx! {
        StackPanel { spacing: 22.0, margin: (24.0, 8.0, 24.0, 24.0),
            {group(pal, "Show", Group::ALL.iter().map(|g| (*g, g.label().to_string())).collect(), f.group,
                move |v| draft.update(|f| f.group = v))}
            {group(pal, "Category", c.categories.iter().map(|cat| (cat.id, cat.name.clone())).collect(), f.category,
                move |v| draft.update(|f| f.category = v))}
            {group(pal, "Time", TimeLimit::ALL.iter().map(|t| (*t, t.label())).collect(), f.time,
                move |v| draft.update(|f| f.time = v))}
            {group(pal, "Skill", Difficulty::ALL.iter().map(|d| (*d, d.label().to_string())).collect(), f.difficulty,
                move |v| draft.update(|f| f.difficulty = v))}
            {group(pal, "Serves", (1..=SERVES_MAX).map(|s| (s, serves_label(s))).collect(), f.serves,
                move |v| draft.update(|f| f.serves = v))}
        }
    };
    rsx! {
        Grid { row_definitions: [auto(), star(1.0), auto()],
            {crate::pages::settings::sheet_header(store, "Filters")}
            Border { Grid.row: 1, {scroll(body)} }
            Grid { Grid.row: 2, column_definitions: [star(1.0), star(1.0)], margin: 20.0,
                {ui::button_el(pal, Kind::Secondary, "Reset", None, !f.is_empty(), move || draft.set(SearchFilter::default())).name("ResetFilters")
                    .horizontal_alignment(HorizontalAlignment::Stretch).margin((0.0, 0.0, 6.0, 0.0))}
                Border { Grid.column: 1, margin: (6.0, 0.0, 0.0, 0.0),
                    {ui::button_el(pal, Kind::Primary, "Apply", None, true, move || {
                        store.filter.set(draft.get_untracked());
                        store.show_tab(crate::store::Tab::Search);
                    }).name("ApplyFilters").horizontal_alignment(HorizontalAlignment::Stretch)}
                }
            }
        }
    }
}
