//! Uno's FiltersPage, in the drawer: chips for the group, the cooking time, the skill level and
//! the serves, then Reset and Apply filter. Nothing changes until Apply.

use crate::model::{Difficulty, Group, SearchFilter, TimeLimit, SERVES};
use crate::store::use_store;
use crate::ui::{self, NavStart, Type};
use ferroui_controls::primitives::ScrollBarVisibility;
use ferroui_view::prelude::*;

fn section(pal: crate::theme::Palette, title: &str, chips: Vec<Element>, width: f64, min: f64) -> Element {
    rsx! {
        StackPanel { spacing: 16.0,
            {ui::text(title.to_string(), Type::TitleSmall, pal.on_surface)}
            {ui::grid(chips, width, min, 4, 8.0)}
        }
    }
}

#[component(rerender)]
pub fn Filters() -> Element {
    let store = use_store();
    let pal = store.pal();
    let draft = use_signal(|| store.filter.get_untracked());
    let f = draft.get();
    // The drawer's width, less the padding.
    let width = {
        let w = store.width.get();
        let panel = if w >= crate::store::WIDE { w * if w > crate::store::WIDEST { 0.33 } else { 0.66 } } else { w };
        panel - 32.0
    };
    let groups: Vec<Element> = Group::ALL
        .iter()
        .map(|&g| {
            ui::chip(pal, g.label(), f.group == Some(g), move || draft.update(|d| d.group = if d.group == Some(g) { None } else { Some(g) }))
        })
        .collect();
    let times: Vec<Element> = TimeLimit::ALL
        .iter()
        .map(|&t| ui::chip(pal, &t.label(), f.time == Some(t), move || draft.update(|d| d.time = if d.time == Some(t) { None } else { Some(t) })))
        .collect();
    let levels: Vec<Element> = Difficulty::ALL
        .iter()
        .map(|&l| {
            ui::chip(pal, l.label(), f.difficulty == Some(l), move || {
                draft.update(|d| d.difficulty = if d.difficulty == Some(l) { None } else { Some(l) })
            })
        })
        .collect();
    let serves: Vec<Element> = SERVES
        .iter()
        .map(|&n| ui::chip(pal, &n.to_string(), f.serves == Some(n), move || draft.update(|d| d.serves = if d.serves == Some(n) { None } else { Some(n) })))
        .collect();
    rsx! {
        Grid { name: "FiltersPage", background: pal.surface, row_definitions: [auto(), star(1.0), px(100.0)],
            {ui::nav_bar(store, NavStart::Close("Filters".into()), vec![])}
            ScrollViewer { Grid.row: 1, horizontal_scroll_bar_visibility: ScrollBarVisibility::Disabled,
                StackPanel { margin: 16.0, spacing: 32.0,
                    {section(pal, "Recipe Categories", groups, width, 120.0)}
                    {section(pal, "Cooking Time", times, width, 90.0)}
                    {section(pal, "Skill Level", levels, width, 140.0)}
                    {section(pal, "Serves", serves, width, 50.0)}
                }
            }
            Grid { Grid.row: 2, column_definitions: [star(1.0), star(1.0)], column_spacing: 16.0, margin: (16.0, 24.0),
                {ui::secondary_button(pal, "Reset", move || draft.set(SearchFilter::default())).horizontal_alignment(ferroui_base::layout::HorizontalAlignment::Stretch)}
                {ui::primary_button(pal, "Apply filter", true, move || batch(|| { store.filter.set(draft.get_untracked()); store.close_sheet(); })).height(60.0)
                    .horizontal_alignment(ferroui_base::layout::HorizontalAlignment::Stretch).set(Grid::column_property(), 1)}
            }
        }
    }
}
