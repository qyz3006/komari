#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![feature(variant_count)]
#![feature(map_try_insert)]
#![feature(push_mut)]
#![feature(iter_intersperse)]

use std::{env::current_exe, io::stdout, string::ToString, sync::LazyLock};

use actions::ActionsScreen;
use backend::{Character, Localization, Map, Settings};
use characters::CharactersScreen;
#[cfg(debug_assertions)]
use debug::DebugScreen;
use dioxus::{
    desktop::{
        WindowBuilder,
        tao::platform::windows::WindowBuilderExtWindows,
        wry::dpi::{PhysicalSize, Size},
    },
    prelude::*,
};
use fern::Dispatch;
use log::{Level, LevelFilter};
use minimap::MinimapScreen;
use rand::distr::{Alphanumeric, SampleString};
use settings::SettingsScreen;

use crate::localization::LocalizationScreen;

mod actions;
mod characters;
mod components;
#[cfg(debug_assertions)]
mod debug;
mod localization;
mod minimap;
mod settings;

const TAILWIND_CSS: Asset = asset!("public/tailwind.css");
const TAILWIND_STYLES: &str = include_str!(env!("TAILWIND_CSS"));
const AUTO_NUMERIC_JS: Asset = asset!("public/autoNumeric.min.js");
const SORTABLE_JS: Asset = asset!("public/Sortable.min.js");
const TAB_ACTIONS: &str = "Actions";
const TAB_CHARACTERS: &str = "Characters";
const TAB_SETTINGS: &str = "Settings";
const TAB_LOCALIZATION: &str = "Localization";
#[cfg(debug_assertions)]
const TAB_DEBUG: &str = "Debug";

static TABS: LazyLock<Vec<String>> = LazyLock::new(|| {
    vec![
        TAB_ACTIONS.to_string(),
        TAB_CHARACTERS.to_string(),
        TAB_SETTINGS.to_string(),
        TAB_LOCALIZATION.to_string(),
        #[cfg(debug_assertions)]
        TAB_DEBUG.to_string(),
    ]
});

/// Global log level: debug builds keep everything, release builds keep INFO and above.
fn log_level() -> LevelFilter {
    if cfg!(debug_assertions) {
        LevelFilter::Debug
    } else {
        LevelFilter::Info
    }
}

/// Decides which records reach stdout and `log.txt`.
///
/// Which module a record came from and how severe it is are two independent axes, so
/// the filter tests both. Our own `backend`/`ui` modules are kept at any level;
/// everything else has to earn its place by severity, which keeps third-party
/// `debug`/`trace` chatter out while letting faults through.
///
/// The severity arm is what makes panics visible: `log_panics::init()` reports with
/// the literal target `panic` (`error!(target: "panic", ...)`), so a target-only
/// filter silently swallowed every panic in release builds — the reason a missing
/// panic line in #1 was misread as "not a panic crash". Third-party crates (`tao`,
/// `wry`, `opencv`) report real faults the same way, so `warn` and above are kept
/// regardless of target; their `info` and below are still dropped.
///
/// The accepted cost: third-party crates can repeat warnings we cannot act on
/// (`tao`/`winit` do this on the windowing path), and `log.txt` is opened once and
/// never rotated, so that noise accumulates for the life of the process. Repeated
/// warnings are still cheaper than losing the one line that explains a crash —
/// `log.txt` is the durable surface here, since release builds are
/// `windows_subsystem = "windows"` and have no console attached to stdout.
fn should_log(metadata: &log::Metadata) -> bool {
    let target = metadata.target();
    // `log::Level` is `Ord` by design (Error < Warn < Info < Debug < Trace), so this
    // compares severity, not identity: Error and Warn pass, Info and below do not.
    target.starts_with("backend") || target.starts_with("ui") || metadata.level() <= Level::Warn
}

fn main() {
    Dispatch::new()
        .format(|out, message, record| {
            out.finish(format_args!(
                "[{} {} {}] {}",
                humantime::format_rfc3339(std::time::SystemTime::now()),
                record.level(),
                record.target(),
                message
            ))
        })
        .level(log_level())
        .filter(should_log)
        .chain(stdout())
        .chain(fern::log_file(current_exe().unwrap().parent().unwrap().join("log.txt")).unwrap())
        .apply()
        .unwrap();
    log_panics::init();

    backend::init();
    let window = WindowBuilder::new()
        .with_drag_and_drop(false)
        .with_inner_size(Size::new(PhysicalSize::new(1024, 483)))
        .with_min_inner_size(Size::new(PhysicalSize::new(320, 483)))
        .with_title(Alphanumeric.sample_string(&mut rand::rng(), 16));
    let cfg = dioxus::desktop::Config::default()
        .with_menu(None)
        .with_window(window);
    dioxus::LaunchBuilder::desktop().with_cfg(cfg).launch(App);
}

#[derive(Clone, Copy)]
pub struct AppState {
    map: Signal<Option<Map>>,
    map_preset: Signal<Option<String>>,
    character: Signal<Option<Character>>,
    settings: Signal<Option<Settings>>,
    localization: Signal<Option<Localization>>,
    position: Signal<(i32, i32)>,
}

#[component]
fn App() -> Element {
    let mut selected_tab = use_signal(|| TAB_CHARACTERS.to_string());

    use_context_provider(|| AppState {
        map: Signal::new(None),
        map_preset: Signal::new(None),
        character: Signal::new(None),
        settings: Signal::new(None),
        localization: Signal::new(None),
        position: Signal::new((0, 0)),
    });

    rsx! {
        style { {TAILWIND_STYLES} }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        document::Script { src: AUTO_NUMERIC_JS }
        document::Script { src: SORTABLE_JS }
        div { class: "flex min-w-3xl lg:min-w-5xl min-h-120 h-full",
            MinimapScreen {}
            div { class: "flex-grow flex flex-col lg:flex-row z-1",
                Tabs {
                    tabs: TABS.clone(),
                    on_select_tab: move |tab| {
                        selected_tab.set(tab);
                    },
                    selected_tab: selected_tab(),
                }
                div { class: "relative w-full h-full overflow-x-hidden overflow-y-auto pl-2 lg:pl-0",
                    match selected_tab().as_str() {
                        TAB_ACTIONS => rsx! {
                            ActionsScreen {}
                        },
                        TAB_CHARACTERS => rsx! {
                            CharactersScreen {}
                        },
                        TAB_SETTINGS => rsx! {
                            SettingsScreen {}
                        },
                        TAB_LOCALIZATION => rsx! {
                            LocalizationScreen {}
                        },
                        #[cfg(debug_assertions)]
                        TAB_DEBUG => rsx! {
                            DebugScreen {}
                        },
                        _ => unreachable!(),
                    }
                }
            }
        }
    }
}

#[derive(PartialEq, Props, Clone)]
struct TabsProps {
    tabs: Vec<String>,
    on_select_tab: EventHandler<String>,
    selected_tab: String,
}

#[component]
fn Tabs(
    TabsProps {
        tabs,
        on_select_tab,
        selected_tab,
    }: TabsProps,
) -> Element {
    rsx! {
        div { class: "flex flex-row lg:flex-col px-2 gap-3",
            for tab in tabs {
                Tab {
                    name: tab.clone(),
                    selected: selected_tab == tab,
                    on_click: move |_| {
                        on_select_tab(tab.clone());
                    },
                }
            }
        }
    }
}

#[component]
fn Tab(name: String, selected: bool, on_click: EventHandler) -> Element {
    let selected_class = if selected { "bg-secondary-surface" } else { "" };

    rsx! {
        button {
            class: "flex items-center pl-2 w-32 h-10 {selected_class} hover:bg-secondary-surface",
            onclick: move |_| {
                on_click(());
            },
            p { class: "text-primary-text font-medium", {name} }
        }
    }
}

#[cfg(test)]
mod tests {
    use log::{Level, Metadata};

    use super::should_log;

    fn record(level: Level, target: &'static str) -> Metadata<'static> {
        Metadata::builder().level(level).target(target).build()
    }

    // `log_panics::init()` reports with the literal target `panic`; a target-only
    // filter dropped it, which is the bug this guards.
    #[test]
    fn keeps_panic_records() {
        assert!(should_log(&record(Level::Error, "panic")));
    }

    #[test]
    fn keeps_third_party_faults() {
        assert!(should_log(&record(Level::Error, "opencv::error")));
        assert!(should_log(&record(
            Level::Warn,
            "tao::platform::windows::runner"
        )));
        assert!(should_log(&record(Level::Error, "dioxus::desktop")));
    }

    #[test]
    fn keeps_our_own_records() {
        assert!(should_log(&record(Level::Debug, "backend/player")));
        assert!(should_log(&record(Level::Debug, "ui/actions")));
        assert!(should_log(&record(Level::Info, "backend/services")));
    }

    #[test]
    fn still_drops_third_party_chatter() {
        assert!(!should_log(&record(
            Level::Debug,
            "tao::platform::windows::runner"
        )));
        assert!(!should_log(&record(Level::Info, "wry::webview")));
        assert!(!should_log(&record(Level::Trace, "dioxus::core")));
    }
}
