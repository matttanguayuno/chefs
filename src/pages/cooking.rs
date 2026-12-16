//! Live cooking: one step at a time with a timer, Back / Next / Done, then a completion view
//! with Previous and Favorite (which returns Home and clears the back stack).

use crate::fonts;
use crate::icons::{icon, icon_filled, Icon};
use crate::model::{clock, duration_label};
use crate::store::{use_store, Route, Tab};
use crate::ui::{self, Kind};
use ferroui_base::layout::{HorizontalAlignment, VerticalAlignment};
use ferroui_base::media::{FontWeight, TextAlignment, TextWrapping};
use ferroui_base::threading::{DispatcherPriority, DispatcherTimer};
use ferroui_view::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

#[component(rerender)]
pub fn Cooking(id: u32) -> Element {
    let store = use_store();
    let pal = store.pal();
    let recipe = store.catalogue.recipe(id);
    let total = recipe.steps.len();
    // `step == total` is the completion view.
    let step = use_signal(|| 0usize);
    let left = use_signal(|| recipe.steps[0].minutes * 60);
    let running = use_signal(|| false);
    let timer = use_hook(|| Rc::new(RefCell::new(None)));
    let minutes: Vec<u32> = recipe.steps.iter().map(|s| s.minutes).collect();

    let go = {
        let minutes = minutes.clone();
        move |to: usize| {
            batch(|| {
                running.set(false);
                step.set(to);
                if let Some(m) = minutes.get(to) {
                    left.set(m * 60);
                }
            });
        }
    };

    // The timer ticks once a second while running; it stops itself at zero.
    let on = running.get();
    use_effect_with(on, move |on| {
        let mut slot = timer.borrow_mut();
        *slot = None;
        if *on {
            *slot = Some(DispatcherTimer::run(
                move || {
                    let now = left.get_untracked();
                    if now <= 1 {
                        batch(|| {
                            left.set(0);
                            running.set(false);
                            store.toast.set(Some("Time's up for this step".into()));
                        });
                        false
                    } else {
                        left.set(now - 1);
                        true
                    }
                },
                Duration::from_secs(1),
                DispatcherPriority::NORMAL,
            ));
        }
    });

    let s = step.get();
    let narrow = store.narrow();
    let close = ui::icon_button(pal, Icon::Close, "Stop cooking", move || store.back()).name("StopCooking");

    if s >= total {
        let fav = store.is_favourite(id);
        let go_prev = go.clone();
        return rsx! {
            Grid { row_definitions: [auto(), star(1.0), auto()], max_width: 560.0, margin: 20.0,
                Border { horizontal_alignment: HorizontalAlignment::Right, {close} }
                StackPanel { Grid.row: 1, name: "Completed", spacing: 18.0, vertical_alignment: VerticalAlignment::Center,
                    Grid { width: 220.0, height: 220.0, horizontal_alignment: HorizontalAlignment::Center,
                        Border { corner_radius: 110.0, clip_to_bounds: true, {ui::dish(recipe, 110.0)} }
                        Border { width: 64.0, height: 64.0, corner_radius: 32.0, background: pal.accent,
                            horizontal_alignment: HorizontalAlignment::Right, vertical_alignment: VerticalAlignment::Bottom,
                            Border { horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center, {icon(Icon::Check, 32.0, pal.on_accent)} }
                        }
                    }
                    TextBlock { text: "Dinner is served", font_family: fonts::heading(), font_weight: FontWeight::ExtraBold, font_size: 32.0,
                        foreground: pal.text, text_alignment: TextAlignment::Center, horizontal_alignment: HorizontalAlignment::Center }
                    TextBlock { text: format!("You cooked {}. Save it to your favourites to find it again.", recipe.name), font_family: fonts::body(),
                        font_size: 16.0, foreground: pal.muted, text_wrapping: TextWrapping::Wrap, text_alignment: TextAlignment::Center }
                }
                Grid { Grid.row: 2, column_definitions: [star(1.0), star(1.0)],
                    {ui::button_el(pal, Kind::Secondary, "Previous", Some(Icon::Back), true, move || go_prev(total - 1)).name("Previous")
                        .horizontal_alignment(HorizontalAlignment::Stretch).margin((0.0, 0.0, 6.0, 0.0))}
                    Border { Grid.column: 1, margin: (6.0, 0.0, 0.0, 0.0),
                        {ui::button_el(pal, Kind::Primary, if fav { "Done" } else { "Favorite" }, Some(Icon::Heart), true, move || {
                            batch(|| {
                                if !store.is_favourite(id) {
                                    store.toggle_favourite(id);
                                }
                                store.tab.set(Tab::Home);
                                store.reset_to(Route::Main);
                            });
                        }).name("FavoriteDone").horizontal_alignment(HorizontalAlignment::Stretch)}
                    }
                }
            }
        };
    }

    let st = &recipe.steps[s];
    let secs = left.get();
    let full = st.minutes * 60;
    let progress: Vec<Element> = (0..total)
        .map(|i| rsx! { Border { height: 6.0, corner_radius: 3.0, margin: (2.0, 0.0), background: if i <= s { pal.primary } else { pal.border } } })
        .collect();
    let progress = crate::ui::keyed(progress);
    let chips = |items: &[String], fill: bool| -> Vec<Element> {
        items
            .iter()
            .map(|t| rsx! { Border { background: if fill { pal.primary_soft } else { pal.sunken }, corner_radius: 14.0, padding: (12.0, 6.0),
                {ui::label(t.clone(), 13.0, pal.text, FontWeight::Medium)} } })
            .collect::<Vec<_>>()
    };
    let chips = move |items: &[String], fill: bool| ui::keyed(chips(items, fill));
    let ingredients = chips(&st.ingredients, true);
    let cookware = chips(&st.cookware, false);
    let has_ingredients = !ingredients.is_empty();
    let go_back = go.clone();
    let go_next = go.clone();
    let timer_panel = rsx! {
        Border { name: "Timer", background: pal.surface, corner_radius: 22.0, padding: 18.0, border_brush: pal.border, border_thickness: 1.0,
            Grid { column_definitions: [star(1.0), auto(), auto()],
                StackPanel { vertical_alignment: VerticalAlignment::Center,
                    {ui::label("Step timer", 13.0, pal.muted, FontWeight::SemiBold)}
                    TextBlock { name: "TimerText", text: clock(secs), font_family: fonts::heading(), font_weight: FontWeight::ExtraBold, font_size: 40.0,
                        foreground: if secs == 0 { pal.beet } else { pal.text } }
                }
                Border { Grid.column: 1, margin: (0.0, 0.0, 8.0, 0.0), vertical_alignment: VerticalAlignment::Center,
                    {ui::icon_button(pal, Icon::Reset, "Reset timer", move || batch(|| { running.set(false); left.set(full); })).name("ResetTimer")
                        .background(pal.sunken)}
                }
                Border { Grid.column: 2, vertical_alignment: VerticalAlignment::Center,
                    {button().name("TimerToggle").content(icon_filled(if on { Icon::Pause } else { Icon::Play }, 24.0, pal.on_primary, if on { None } else { Some(pal.on_primary) }))
                        .width(56.0).height(56.0).corner_radius(28.0).background(pal.primary).is_enabled(secs > 0)
                        .automation_properties_name(if on { "Pause timer" } else { "Start timer" })
                        .on_click(move |_| running.update(|r| *r = !*r))}
                }
            }
        }
    };
    let text = rsx! {
        StackPanel { spacing: 14.0,
            {ui::label(format!("STEP {} OF {}", s + 1, total), 13.0, pal.primary, FontWeight::Bold)}
            TextBlock { name: "StepTitle", text: st.title.clone(), font_family: fonts::heading(), font_weight: FontWeight::ExtraBold, font_size: 28.0,
                foreground: pal.text, text_wrapping: TextWrapping::Wrap }
            {ui::body(st.description.clone(), 17.0, pal.text)}
            {ui::label(format!("About {}", duration_label(st.minutes)), 14.0, pal.muted, FontWeight::Medium)}
            if has_ingredients {
                {ui::label("You'll need", 14.0, pal.text, FontWeight::Bold)}
                WrapPanel { item_spacing: 8.0, line_spacing: 8.0, {ingredients} }
            }
            {ui::label("Cookware", 14.0, pal.text, FontWeight::Bold)}
            WrapPanel { item_spacing: 8.0, line_spacing: 8.0, {cookware} }
        }
    };
    let art = rsx! {
        Grid { height: if narrow { 180.0 } else { 300.0 },
            {ui::dish(recipe, 24.0)}
            Border { background: pal.accent, corner_radius: 16.0, padding: (14.0, 6.0), margin: 14.0,
                horizontal_alignment: HorizontalAlignment::Left, vertical_alignment: VerticalAlignment::Top,
                {ui::label(format!("Step {}", s + 1), 14.0, pal.on_accent, FontWeight::Bold)} }
        }
    };
    let content = if narrow {
        rsx! { StackPanel { spacing: 16.0, {art} {timer_panel} {text} } }
    } else {
        rsx! { Grid { column_definitions: [star(1.0), star(1.0)],
            StackPanel { spacing: 16.0, margin: (0.0, 0.0, 14.0, 0.0), {art} {timer_panel} }
            Border { Grid.column: 1, margin: (14.0, 0.0, 0.0, 0.0), {text} } } }
    };
    let last = s + 1 == total;
    rsx! {
        Grid { row_definitions: [auto(), auto(), star(1.0), auto()], max_width: 1100.0,
            Grid { column_definitions: [star(1.0), auto()], margin: (16.0, 12.0, 8.0, 0.0),
                Border { vertical_alignment: VerticalAlignment::Center, {ui::heading(recipe.name.clone(), 18.0, pal.text)} }
                Border { Grid.column: 1, {close} }
            }
            Grid { Grid.row: 1, name: "Progress", margin: (14.0, 8.0),
                column_definitions: (0..total).map(|_| star(1.0)).collect::<Vec<_>>(),
                {ui::keyed(progress.into_iter().enumerate().map(|(i, p)| rsx! { Border { Grid.column: i as i32, {p} } }).collect())}
            }
            Border { Grid.row: 2, {crate::pages::scroll(rsx! { Border { margin: 16.0, {content} } })} }
            Grid { Grid.row: 3, column_definitions: [star(1.0), star(1.0)], margin: 16.0,
                {ui::button_el(pal, Kind::Secondary, "Back", Some(Icon::Back), s > 0, move || go_back(s - 1)).name("StepBack")
                    .horizontal_alignment(HorizontalAlignment::Stretch).margin((0.0, 0.0, 6.0, 0.0))}
                Border { Grid.column: 1, margin: (6.0, 0.0, 0.0, 0.0),
                    {ui::button_el(pal, Kind::Primary, if last { "Done" } else { "Next" }, Some(if last { Icon::Check } else { Icon::Forward }), true,
                        move || go_next(s + 1)).name("StepNext").horizontal_alignment(HorizontalAlignment::Stretch)}
                }
            }
        }
    }
}

