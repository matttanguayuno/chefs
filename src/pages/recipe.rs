//! A recipe: time, difficulty, calories, author; tabs Ingredients, Steps, Reviews and
//! Nutrition; favourite, share, review votes, and Start cooking.

use crate::fonts;
use crate::icons::{icon, icon_filled, Icon};
use crate::model::{duration_label, vote_counts, Nutrition, Recipe, Vote};
use crate::pages::scroll;
use crate::store::{use_store, Route, Sheet, Store};
use crate::theme::{alpha, hex};
use crate::ui::{self, Kind};
use ferroui_base::input::platform::ClipboardExtensions;
use ferroui_base::layout::{HorizontalAlignment, Orientation, VerticalAlignment};
use ferroui_base::media::{FontWeight, TextWrapping};
use ferroui_base::threading::Dispatcher;
use ferroui_controls::TopLevel;
use ferroui_view::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Part {
    Ingredients,
    Steps,
    Reviews,
    Nutrition,
}

/// The text Share copies.
pub fn share_text(store: Store, recipe: &Recipe) -> String {
    let mut text = format!(
        "{} by {} ({}, serves {})\n\n",
        recipe.name,
        store.catalogue.user(recipe.author).name,
        duration_label(recipe.minutes),
        recipe.serves
    );
    for i in &recipe.ingredients {
        text.push_str(&format!("- {} {}\n", i.quantity, i.name));
    }
    text.push('\n');
    for (n, s) in recipe.steps.iter().enumerate() {
        text.push_str(&format!("{}. {}: {}\n", n + 1, s.title, s.description));
    }
    text.push_str("\nShared from Ladle");
    text
}

fn stat(store: Store, glyph: Icon, value: String, caption: &str) -> Element {
    let pal = store.pal();
    let caption = caption.to_string();
    rsx! {
        StackPanel { spacing: 4.0, horizontal_alignment: HorizontalAlignment::Center,
            Border { horizontal_alignment: HorizontalAlignment::Center, {icon(glyph, 22.0, pal.primary)} }
            TextBlock { text: value, font_family: fonts::heading(), font_weight: FontWeight::Bold, font_size: 16.0, foreground: pal.text,
                horizontal_alignment: HorizontalAlignment::Center }
            TextBlock { text: caption, font_family: fonts::body(), font_size: 12.0, foreground: pal.muted, horizontal_alignment: HorizontalAlignment::Center }
        }
    }
}

fn ingredients(store: Store, recipe: &Recipe) -> Element {
    let pal = store.pal();
    let rows: Vec<Element> = recipe
        .ingredients
        .iter()
        .enumerate()
        .map(|(i, ing)| {
            let dot = hex(&recipe.colors[i % 2]);
            rsx! {
                Grid { column_definitions: [auto(), star(1.0), auto()], min_height: 48.0,
                    Border { width: 36.0, height: 36.0, corner_radius: 18.0, background: alpha(dot, 50), vertical_alignment: VerticalAlignment::Center,
                        TextBlock { text: ing.name.chars().next().unwrap_or(' ').to_string(), font_family: fonts::heading(), font_weight: FontWeight::Bold,
                            foreground: pal.text, horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center }
                    }
                    Border { Grid.column: 1, margin: (14.0, 0.0), {ui::label(ing.name.clone(), 15.0, pal.text, FontWeight::Medium)} }
                    Border { Grid.column: 2, {ui::label(ing.quantity.clone(), 14.0, pal.muted, FontWeight::Normal)} }
                }
            }
        })
        .collect();
    let rows = crate::ui::keyed(rows);
    rsx! { StackPanel { name: "Ingredients", spacing: 4.0,
        {ui::label(format!("For {} {}", recipe.serves, if recipe.serves == 1 { "person" } else { "people" }), 13.0, pal.muted, FontWeight::SemiBold)}
        {rows} } }
}

fn steps(store: Store, recipe: &Recipe) -> Element {
    let pal = store.pal();
    let rows: Vec<Element> = recipe
        .steps
        .iter()
        .enumerate()
        .map(|(i, s)| {
            rsx! {
                Grid { column_definitions: [auto(), star(1.0)], margin: (0.0, 6.0),
                    Border { width: 32.0, height: 32.0, corner_radius: 16.0, background: pal.primary, vertical_alignment: VerticalAlignment::Top,
                        TextBlock { text: (i + 1).to_string(), font_family: fonts::heading(), font_weight: FontWeight::Bold, foreground: pal.on_primary,
                            horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center }
                    }
                    StackPanel { Grid.column: 1, margin: (14.0, 2.0, 0.0, 0.0), spacing: 4.0,
                        Grid { column_definitions: [star(1.0), auto()],
                            {ui::label(s.title.clone(), 16.0, pal.text, FontWeight::Bold)}
                            Border { Grid.column: 1, {ui::label(duration_label(s.minutes), 13.0, pal.muted, FontWeight::Medium)} }
                        }
                        {ui::body(s.description.clone(), 15.0, pal.muted)}
                    }
                }
            }
        })
        .collect();
    let rows = crate::ui::keyed(rows);
    rsx! { StackPanel { name: "Steps", spacing: 6.0, {rows} } }
}

fn vote_button(store: Store, recipe: u32, review: usize, kind: Vote, count: usize, mine: bool) -> Element {
    let pal = store.pal();
    let (glyph, name) = match kind {
        Vote::Like => (Icon::ThumbUp, "Like"),
        Vote::Dislike => (Icon::ThumbDown, "Dislike"),
    };
    let fg = if mine { pal.on_primary } else { pal.muted };
    button()
        .name(format!("{name}{review}"))
        .content(rsx! { StackPanel { orientation: Orientation::Horizontal, spacing: 6.0,
            {icon(glyph, 16.0, fg)} {ui::label(count.to_string(), 13.0, fg, FontWeight::SemiBold)} } })
        .background(if mine { pal.primary } else { pal.sunken })
        .corner_radius(14.0)
        .padding((10.0, 5.0))
        .automation_properties_name(format!("{name}, {count}"))
        .on_click(move |_| store.vote(recipe, review, kind))
        .into()
}

fn reviews(store: Store, recipe: &Recipe) -> Element {
    let pal = store.pal();
    if recipe.reviews.is_empty() {
        return ui::empty_state(pal, Icon::ThumbUp, "No reviews yet", "Cook it and be the first to say how it went.");
    }
    let rows: Vec<Element> = recipe
        .reviews
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let mine = store.vote_of(recipe.id, i);
            let (likes, dislikes) = vote_counts(r, mine);
            let author = store.catalogue.user(r.author);
            let when = match r.days_ago {
                0 => "today".to_string(),
                1 => "yesterday".to_string(),
                d => format!("{d} days ago"),
            };
            let author_id = author.id;
            ui::card(pal, rsx! {
                StackPanel { margin: 16.0, spacing: 10.0,
                    Grid { column_definitions: [auto(), star(1.0)],
                        {button().content(ui::avatar(&author.name, 36.0)).corner_radius(18.0).automation_properties_name(author.name.clone())
                            .on_click(move |_| store.open(Sheet::Profile(author_id)))}
                        StackPanel { Grid.column: 1, margin: (10.0, 0.0), vertical_alignment: VerticalAlignment::Center,
                            {ui::label(author.name.clone(), 14.0, pal.text, FontWeight::Bold)}
                            {ui::label(when, 12.0, pal.muted, FontWeight::Normal)}
                        }
                    }
                    {ui::body(r.text.clone(), 15.0, pal.text)}
                    StackPanel { orientation: Orientation::Horizontal, spacing: 8.0,
                        {vote_button(store, recipe.id, i, Vote::Like, likes, mine == Some(Vote::Like))}
                        {vote_button(store, recipe.id, i, Vote::Dislike, dislikes, mine == Some(Vote::Dislike))}
                    }
                }
            })
            .into()
        })
        .collect();
    let rows = crate::ui::keyed(rows);
    rsx! { StackPanel { name: "Reviews", spacing: 12.0, {rows} } }
}

/// The nutrition chart: one bar per nutrient against a daily reference.
pub fn nutrition(store: Store, recipe: &Recipe) -> Element {
    let pal = store.pal();
    let n = recipe.nutrition;
    let shares = n.shares();
    let colors = [pal.primary, pal.accent, pal.beet];
    let rows: Vec<Element> = [("Protein", n.protein, Nutrition::DAILY.protein), ("Carbs", n.carbs, Nutrition::DAILY.carbs), ("Fat", n.fat, Nutrition::DAILY.fat)]
        .into_iter()
        .enumerate()
        .map(|(i, (name, grams, daily))| {
            let share = shares[i];
            rsx! {
                StackPanel { spacing: 8.0,
                    Grid { column_definitions: [star(1.0), auto()],
                        {ui::label(name, 15.0, pal.text, FontWeight::Bold)}
                        Border { Grid.column: 1, {ui::label(format!("{grams:.0} g of {daily:.0} g  ·  {:.0}%", share * 100.0), 13.0, pal.muted, FontWeight::Medium)} }
                    }
                    Grid { height: 14.0,
                        column_definitions: [star(share.max(0.001)), star((1.0 - share).max(0.001))],
                        Border { Grid.column_span: 2, corner_radius: 7.0, background: pal.sunken }
                        Border { corner_radius: 7.0, background: colors[i] }
                    }
                }
            }
        })
        .collect();
    let rows = crate::ui::keyed(rows);
    rsx! {
        StackPanel { name: "Nutrition", spacing: 18.0,
            Grid { column_definitions: [auto(), star(1.0)],
                Border { width: 92.0, height: 92.0, corner_radius: 46.0, border_thickness: 8.0, border_brush: pal.accent,
                    StackPanel { vertical_alignment: VerticalAlignment::Center,
                        TextBlock { text: recipe.calories.to_string(), font_family: fonts::heading(), font_weight: FontWeight::ExtraBold, font_size: 22.0,
                            foreground: pal.text, horizontal_alignment: HorizontalAlignment::Center }
                        TextBlock { text: "kcal", font_family: fonts::body(), font_size: 12.0, foreground: pal.muted, horizontal_alignment: HorizontalAlignment::Center }
                    }
                }
                Border { Grid.column: 1, margin: (16.0, 0.0, 0.0, 0.0), vertical_alignment: VerticalAlignment::Center,
                    {ui::body("Per serving. Bars show the share of a typical daily amount for an adult.", 14.0, pal.muted)} }
            }
            {rows}
        }
    }
}

fn copy_to_clipboard(source: Option<ferroui_base::Ref<ferroui_base::FerroObject>>, text: String) -> bool {
    let visual = source.and_then(|s| s.cast::<ferroui_base::Visual>());
    let Some(top) = TopLevel::get_top_level(visual.as_deref()) else { return false };
    let Some(clipboard) = top.clipboard() else { return false };
    // The task runs on the dispatcher; its handle does not need to be kept.
    let _ = Dispatcher::ui_thread().spawn_local_with_priority(
        async move {
            let _ = clipboard.set_text_async(Some(&text)).await;
        },
        ferroui_base::threading::DispatcherPriority::DEFAULT,
    );
    true
}

#[component(rerender)]
pub fn RecipePage(id: u32) -> Element {
    let store = use_store();
    let pal = store.pal();
    let part = use_signal(|| Part::Ingredients);
    let recipe = store.catalogue.recipe(id);
    let fav = store.is_favourite(id);
    let narrow = store.narrow();
    let author = store.catalogue.user(recipe.author);
    let author_id = author.id;
    let category = store.catalogue.category(recipe.category).name.clone();
    let share = share_text(store, recipe);
    let current = part.get();
    let parts = [
        (Part::Ingredients, "Ingredients".to_string()),
        (Part::Steps, "Steps".to_string()),
        (Part::Reviews, format!("Reviews ({})", recipe.reviews.len())),
        (Part::Nutrition, "Nutrition".to_string()),
    ];
    let detail = match current {
        Part::Ingredients => ingredients(store, recipe),
        Part::Steps => steps(store, recipe),
        Part::Reviews => reviews(store, recipe),
        Part::Nutrition => nutrition(store, recipe),
    };
    let picture = rsx! {
        Grid { height: if narrow { 260.0 } else { 420.0 },
            {ui::dish(recipe, if narrow { 0.0 } else { 28.0 })}
            Grid { column_definitions: [auto(), star(1.0), auto(), auto()], margin: 14.0, vertical_alignment: VerticalAlignment::Top,
                {ui::disc_button(pal, Icon::Back, "Back", None, move || store.back())}
                StackPanel { Grid.column: 2, orientation: Orientation::Horizontal, spacing: 8.0,
                    {button().name("Share").content(icon(Icon::Share, 20.0, pal.text)).width(40.0).height(40.0).corner_radius(20.0)
                        .background(alpha(pal.surface, 230)).automation_properties_name("Share").tool_tip_tip("Copy recipe")
                        .on_click(move |e| {
                            if copy_to_clipboard(e.source(), share.clone()) {
                                store.toast.set(Some("Recipe copied to the clipboard".into()));
                            }
                        })}
                    {button().name("Favourite").content(icon_filled(Icon::Heart, 20.0, if fav { pal.beet } else { pal.text }, if fav { Some(pal.beet) } else { None }))
                        .width(40.0).height(40.0).corner_radius(20.0).background(alpha(pal.surface, 230))
                        .automation_properties_name(if fav { "Remove from favourites" } else { "Add to favourites" })
                        .on_click(move |_| store.toggle_favourite(id))}
                }
            }
        }
    };
    let info = rsx! {
        StackPanel { spacing: 16.0,
            StackPanel { spacing: 6.0,
                {ui::label(category.to_uppercase(), 12.0, pal.primary, FontWeight::Bold)}
                TextBlock { name: "RecipeName", text: recipe.name.clone(), font_family: fonts::heading(), font_weight: FontWeight::ExtraBold,
                    font_size: if narrow { 28.0 } else { 34.0 }, foreground: pal.text, text_wrapping: TextWrapping::Wrap }
                {button().name("Author").content(rsx! { StackPanel { orientation: Orientation::Horizontal, spacing: 8.0,
                        {ui::avatar(&author.name, 28.0)} {ui::label(format!("by {}", author.name), 14.0, pal.muted, FontWeight::SemiBold)} } })
                    .horizontal_alignment(HorizontalAlignment::Left).padding((0.0, 4.0)).corner_radius(14.0)
                    .automation_properties_name(format!("Recipe by {}", author.name))
                    .on_click(move |_| store.open(Sheet::Profile(author_id)))}
            }
            Border { background: pal.surface, corner_radius: 18.0, padding: (8.0, 14.0), border_brush: pal.border, border_thickness: 1.0,
                UniformGrid { columns: 4,
                    {stat(store, Icon::Clock, duration_label(recipe.minutes), "Time")}
                    {stat(store, Icon::Level, recipe.difficulty.label().to_string(), "Skill")}
                    {stat(store, Icon::Flame, recipe.calories.to_string(), "kcal")}
                    {stat(store, Icon::Person, recipe.serves.to_string(), "Serves")}
                }
            }
            {ui::tab_bar(pal, &parts, current, move |p| part.set(p))}
            {detail}
        }
    };
    let start = ui::button_el(pal, Kind::Primary, "Start cooking", Some(Icon::Play), true, move || store.go(Route::Cooking(id)))
        .name("StartCooking")
        .horizontal_alignment(HorizontalAlignment::Stretch);
    if narrow {
        rsx! {
            Grid { row_definitions: [star(1.0), auto()],
                {scroll(rsx! { StackPanel { {picture} Border { margin: (16.0, 16.0, 16.0, 24.0), {info} } } })}
                Border { Grid.row: 1, background: pal.surface, border_brush: pal.border, border_thickness: (0.0, 1.0, 0.0, 0.0), padding: 12.0, {start} }
            }
        }
    } else {
        rsx! {
            Grid { column_definitions: [star(1.0), star(1.1)], max_width: 1200.0,
                StackPanel { margin: (28.0, 28.0, 14.0, 28.0), spacing: 16.0, {picture} {start} }
                Border { Grid.column: 1, {scroll(rsx! { Border { margin: (14.0, 28.0, 28.0, 28.0), {info} } })} }
            }
        }
    }
}
