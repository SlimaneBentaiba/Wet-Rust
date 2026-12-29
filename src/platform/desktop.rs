//! Desktop entry point (Windows `.exe`): native window, icon and black background.
//!
//! When the `desktop` feature is off (for example a plain `web` build),
//! this falls back to the default Dioxus launcher.

use dioxus::prelude::*;

pub fn launch(app: fn() -> Element) {
    #[cfg(feature = "desktop")]
    {
        use dioxus::desktop::{icon_from_memory, Config, LogicalSize, WindowBuilder};
        use dioxus::desktop::tao::window::Icon;

        let icon = icon_from_memory::<Icon>(include_bytes!("../../assets/icon-dark-512.png")).ok();

        let mut window = WindowBuilder::new()
            .with_title("Wet")
            .with_inner_size(LogicalSize::new(1100.0, 840.0))
            .with_min_inner_size(LogicalSize::new(360.0, 600.0));
        if let Some(icon) = icon {
            window = window.with_window_icon(Some(icon));
        }

        let cfg = Config::new()
            .with_window(window)
            .with_background_color((0, 0, 0, 255))
            .with_disable_context_menu(true);

        dioxus::LaunchBuilder::desktop().with_cfg(cfg).launch(app);
    }
    #[cfg(not(feature = "desktop"))]
    {
        dioxus::launch(app);
    }
}
