// SPDX-License-Identifier: GPL-3.0-only

/// The `app` module is used by convention to indicate the main component of our application.
mod app;
mod config;
mod dbus;
mod i18n;

/// The `cosmic::applet::run()` function is the starting point of the applet.
/// It takes the flags that your applet needs before it starts; this applet does
/// not need any, so it passes `()`.
fn main() -> cosmic::iced::Result {
    let requested_languages = i18n_embed::DesktopLanguageRequester::requested_languages();
    i18n::init(&requested_languages);

    cosmic::applet::run::<app::LaunchControl>(())
}
