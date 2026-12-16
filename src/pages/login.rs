//! Uno's LoginPage and RegistrationPage. The sign-in is mocked, as in Uno: any user name and
//! password, Apple, Google and Sign Up all sign in as the sample user.

use crate::icons::{icon, Icon};
use crate::model::can_login;
use crate::store::{use_store, Route};
use crate::ui::{self, Type};
use ferroui_base::layout::{HorizontalAlignment, Orientation, VerticalAlignment};
use ferroui_view::prelude::*;

fn page(name: &str, body: Vec<Element>, pal: crate::theme::Palette) -> Element {
    let body = ui::keyed(body);
    rsx! {
        Border { name: name.to_string(), background: pal.surface,
            ScrollViewer {
                StackPanel { spacing: 32.0, max_width: 436.0, margin: 32.0, vertical_alignment: VerticalAlignment::Center, {body} }
            }
        }
    }
}

fn footer(pal: crate::theme::Palette, prompt: &str, action: &str, on: impl Fn() + 'static) -> Element {
    rsx! {
        StackPanel { orientation: Orientation::Horizontal, spacing: 4.0, horizontal_alignment: HorizontalAlignment::Center,
            {ui::text(prompt.to_string(), Type::LabelLarge, pal.on_surface).vertical_alignment(VerticalAlignment::Center)}
            {ui::text_button(pal, action, None, on)}
        }
    }
}

#[component(rerender)]
pub fn Login() -> Element {
    let store = use_store();
    let pal = store.pal();
    let user = use_signal(String::new);
    let password = use_signal(String::new);
    let remember = use_signal(|| false);
    let enabled = can_login(&user.get(), &password.get());
    let fields = rsx! {
        StackPanel { spacing: 16.0,
            {ui::text_field(pal, user, "Username", Some((Icon::PersonOutline, pal.on_surface_variant))).name("LoginUsername")}
            {ui::text_field(pal, password, "Password", Some((Icon::Lock, pal.on_surface_variant))).password_char('•').name("LoginPassword")}
            Grid { column_definitions: [star(1.0), auto()],
                CheckBox { name: "RememberMe", is_checked: remember.two_way(), vertical_alignment: VerticalAlignment::Center,
                    content: ui::text("Remember me", Type::LabelMedium, pal.on_surface_variant) }
                Border { Grid.column: 1, {ui::text_button(pal, "Forgot password?", None, || {})} }
            }
            {ui::primary_button(pal, "Login", enabled, move || store.sign_in()).name("LoginButton").margin((0.0, -2.0, 0.0, 0.0)).horizontal_alignment(HorizontalAlignment::Stretch)}
        }
    };
    let providers = rsx! {
        StackPanel { spacing: 8.0,
            {ui::tonal_button(pal, "Sign in with Apple", Icon::AppleBrand, move || store.sign_in()).horizontal_alignment(HorizontalAlignment::Stretch)}
            {ui::tonal_button(pal, "Sign in with Google", Icon::GoogleBrand, move || store.sign_in()).horizontal_alignment(HorizontalAlignment::Stretch)}
        }
    };
    page(
        "LoginPage",
        vec![
            ui::logo_with_icon(store),
            fields,
            ui::divider(pal),
            providers,
            footer(pal, "Not a member?", "Register Now", move || store.reset_to(Route::Register)),
        ],
        pal,
    )
}

#[component(rerender)]
pub fn Register() -> Element {
    let store = use_store();
    let pal = store.pal();
    let user = use_signal(String::new);
    let email = use_signal(String::new);
    let password = use_signal(String::new);
    let _ = icon;
    let fields = rsx! {
        StackPanel { spacing: 16.0,
            {ui::text_field(pal, user, "Username", Some((Icon::PersonOutline, pal.on_surface_variant)))}
            {ui::text_field(pal, email, "Email", Some((Icon::MailOutline, pal.on_surface_variant)))}
            {ui::text_field(pal, password, "Password", Some((Icon::Lock, pal.on_surface_variant))).password_char('•')}
            {ui::primary_button(pal, "Sign Up", true, move || store.sign_in()).name("SignUp").horizontal_alignment(HorizontalAlignment::Stretch)}
        }
    };
    page(
        "RegisterPage",
        vec![ui::logo_with_icon(store), fields, footer(pal, "Already a member?", "Login Now", move || store.reset_to(Route::Login))],
        pal,
    )
}
