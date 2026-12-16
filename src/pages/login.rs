//! Login and Register. Sign-in is mocked: any non-blank name and password work.

use crate::fonts;
use crate::icons::{icon, Icon};
use crate::model::{can_register, can_sign_in};
use crate::store::{use_store, Route, Store};
use crate::ui::{self, Kind};
use ferroui_base::layout::{HorizontalAlignment, Orientation, VerticalAlignment};
use ferroui_base::media::{FontWeight, TextAlignment};
use ferroui_view::prelude::*;

fn logo(store: Store) -> Element {
    let pal = store.pal();
    rsx! {
        StackPanel { orientation: Orientation::Horizontal, spacing: 10.0, horizontal_alignment: HorizontalAlignment::Center,
            Border { width: 52.0, height: 52.0, corner_radius: 16.0, background: pal.primary,
                Border { horizontal_alignment: HorizontalAlignment::Center, vertical_alignment: VerticalAlignment::Center,
                    {icon(Icon::Ladle, 30.0, pal.accent)} }
            }
            TextBlock { text: "Ladle", font_family: fonts::heading(), font_weight: FontWeight::ExtraBold, font_size: 38.0,
                foreground: pal.text, vertical_alignment: VerticalAlignment::Center }
        }
    }
}

/// A labelled text field.
pub fn field(store: Store, name: &str, caption: &str, value: Signal<String>, password: bool) -> Element {
    let pal = store.pal();
    let caption = caption.to_string();
    let b = text_box()
        .name(name.to_string())
        .text(value.two_way())
        .placeholder_text(caption.clone())
        .font_family(fonts::body())
        .font_size(16.0)
        .min_height(46.0)
        .padding((14.0, 11.0))
        .corner_radius(12.0)
        .automation_properties_name(caption.clone());
    let b = if password { b.password_char('•') } else { b };
    rsx! {
        StackPanel { spacing: 6.0,
            {ui::label(caption, 13.0, pal.muted, FontWeight::SemiBold)}
            {b}
        }
    }
}

fn frame(store: Store, children: Element) -> Element {
    let pal = store.pal();
    rsx! {
        ScrollViewer {
            Border { max_width: 420.0, margin: (24.0, 40.0), vertical_alignment: VerticalAlignment::Center,
                {ui::card(pal, rsx! { Border { padding: 28.0, {children} } })}
            }
        }
    }
}

#[component(rerender)]
pub fn Login() -> Element {
    let store = use_store();
    let pal = store.pal();
    let user = use_signal(String::new);
    let password = use_signal(String::new);
    let ok = can_sign_in(&user.get(), &password.get());
    frame(
        store,
        rsx! {
            StackPanel { spacing: 16.0,
                {logo(store)}
                TextBlock { text: "Welcome back. Sign in to see your recipes.", font_family: fonts::body(), font_size: 15.0,
                    foreground: pal.muted, text_alignment: TextAlignment::Center }
                {field(store, "Username", "Username", user, false)}
                {field(store, "Password", "Password", password, true)}
                {ui::button_el(pal, Kind::Primary, "Sign in", None, ok, move || store.sign_in(&user.get_untracked())).name("SignIn")
                    .horizontal_alignment(HorizontalAlignment::Stretch)}
                Grid { column_definitions: [star(1.0), auto(), star(1.0)],
                    Border { height: 1.0, background: pal.border, vertical_alignment: VerticalAlignment::Center }
                    Border { Grid.column: 1, margin: (12.0, 0.0), {ui::label("or", 13.0, pal.muted, FontWeight::Medium)} }
                    Border { Grid.column: 2, height: 1.0, background: pal.border, vertical_alignment: VerticalAlignment::Center }
                }
                {ui::button_el(pal, Kind::Secondary, "Continue as guest", Some(Icon::Person), true, move || store.sign_in("guest")).name("Guest")
                    .horizontal_alignment(HorizontalAlignment::Stretch)}
                StackPanel { orientation: Orientation::Horizontal, horizontal_alignment: HorizontalAlignment::Center,
                    {ui::label("New to Ladle?", 14.0, pal.muted, FontWeight::Normal)}
                    {ui::button_el(pal, Kind::Quiet, "Create an account", None, true, move || store.go(Route::Register)).name("ToRegister")
                        .padding((6.0, 4.0)).min_height(32.0)}
                }
            }
        },
    )
}

#[component(rerender)]
pub fn Register() -> Element {
    let store = use_store();
    let pal = store.pal();
    let user = use_signal(String::new);
    let email = use_signal(String::new);
    let password = use_signal(String::new);
    let ok = can_register(&user.get(), &email.get(), &password.get());
    frame(
        store,
        rsx! {
            StackPanel { spacing: 16.0,
                Grid { column_definitions: [auto(), star(1.0)],
                    {ui::icon_button(pal, Icon::Back, "Back", move || store.back()).name("Back")}
                    Border { Grid.column: 1, vertical_alignment: VerticalAlignment::Center, margin: (8.0, 0.0, 0.0, 0.0),
                        {ui::heading("Create your account", 24.0, pal.text)} }
                }
                {field(store, "RegUsername", "Username", user, false)}
                {field(store, "RegEmail", "Email", email, false)}
                {field(store, "RegPassword", "Password", password, true)}
                {ui::button_el(pal, Kind::Primary, "Create account", None, ok,
                    move || store.register(&user.get_untracked(), &email.get_untracked())).name("CreateAccount")
                    .horizontal_alignment(HorizontalAlignment::Stretch)}
            }
        },
    )
}
