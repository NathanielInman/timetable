//! Startup: styles, the daemon subscription, and file watches that restyle
//! the drawer when the bar's stylesheet or Timetable's config changes.

use crate::drawer::{Drawer, Msg};
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use std::cell::RefCell;
use std::time::Duration;
use timetable_core::config::Config;
use timetable_core::protocol::SubKind;

const DEFAULT_CSS: &str = include_str!("style.css");

thread_local! {
    static THEME: RefCell<Option<gtk::CssProvider>> = const { RefCell::new(None) };
    static USER: RefCell<Option<gtk::CssProvider>> = const { RefCell::new(None) };
    static WATCHES: RefCell<Vec<gio::FileMonitor>> = const { RefCell::new(Vec::new()) };
}

fn provider(
    slot: &'static std::thread::LocalKey<RefCell<Option<gtk::CssProvider>>>,
    priority: u32,
) -> Option<gtk::CssProvider> {
    let display = gdk::Display::default()?;
    Some(slot.with(|s| {
        s.borrow_mut()
            .get_or_insert_with(|| {
                let p = gtk::CssProvider::new();
                gtk::style_context_add_provider_for_display(&display, &p, priority);
                p
            })
            .clone()
    }))
}

/// Applies the theme layers in order: built-in, the bar's look, the user's
/// own stylesheet.
pub fn apply_styles(cfg: &Config) {
    if let Some(p) = provider(&THEME, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1) {
        let bar = timetable_core::waybar::load_theme();
        p.load_from_string(&crate::theme::css(bar.as_ref(), cfg));
    }
    if let Some(p) = provider(&USER, gtk::STYLE_PROVIDER_PRIORITY_USER) {
        let user = std::fs::read_to_string(timetable_core::paths::style_file()).unwrap_or_default();
        p.load_from_string(&user);
    }
}

/// The files the drawer's look and behavior come from.
fn watched() -> [std::path::PathBuf; 3] {
    [
        timetable_core::waybar::style_path(),
        timetable_core::paths::style_file(),
        timetable_core::paths::config_file(),
    ]
}

/// When each watched file last changed, links followed: a drawer about to
/// show compares it, so it never opens with an old config whatever a file
/// watch missed.
pub fn stamp() -> [Option<std::time::SystemTime>; 3] {
    watched().map(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok())
}

fn watch(path: std::path::PathBuf, on_change: impl Fn() + Clone + 'static) {
    // A dot-files link reports nothing when the file it points at changes:
    // watch that one too.
    let real = std::fs::canonicalize(&path).ok().filter(|r| *r != path);
    for path in [Some(path), real].into_iter().flatten() {
        let on_change = on_change.clone();
        let file = gio::File::for_path(&path);
        if let Ok(m) = file.monitor_file(gio::FileMonitorFlags::NONE, gio::Cancellable::NONE) {
            m.connect_changed(move |_, _, _, ev| {
                if matches!(
                    ev,
                    gio::FileMonitorEvent::ChangesDoneHint
                        | gio::FileMonitorEvent::Created
                        | gio::FileMonitorEvent::Deleted
                ) {
                    on_change();
                }
            });
            WATCHES.with(|w| w.borrow_mut().push(m));
        }
    }
}

/// Keeps a subscription to the daemon open, reconnecting forever.
fn connection(tx: async_channel::Sender<Msg>) {
    loop {
        if let Ok(events) = timetable_core::protocol::subscribe(SubKind::Board) {
            for ev in events {
                match ev {
                    Ok(e) => {
                        if tx.send_blocking(Msg::Event(e)).is_err() {
                            return;
                        }
                    }
                    Err(_) => break,
                }
            }
            if tx.send_blocking(Msg::Disconnected).is_err() {
                return;
            }
        }
        std::thread::sleep(Duration::from_millis(800));
    }
}

pub fn main() -> glib::ExitCode {
    if std::env::args().any(|a| a == "--version" || a == "-V") {
        println!("timetable-board {}", env!("CARGO_PKG_VERSION"));
        return glib::ExitCode::SUCCESS;
    }
    let app = gtk::Application::builder()
        .application_id("io.github.nathanielinman.Timetable")
        // The daemon decides when a drawer starts; a second one (a dev build)
        // must not hand itself to the first over D-Bus.
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    let built = std::rc::Rc::new(std::cell::Cell::new(false));
    app.connect_activate(move |app| {
        if built.replace(true) {
            return;
        }
        if !gtk4_layer_shell::is_supported() {
            eprintln!("timetable-board: this compositor does not support wlr-layer-shell");
        }
        if let Some(display) = gdk::Display::default() {
            let base = gtk::CssProvider::new();
            base.load_from_string(DEFAULT_CSS);
            gtk::style_context_add_provider_for_display(
                &display,
                &base,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }
        apply_styles(&Config::load().0);
        let (tx, rx) = async_channel::unbounded::<Msg>();
        // One drawer open at a time across the apps: another app's drawer
        // opening closes this one.
        let drawers = {
            let tx = tx.clone();
            bar_anchor::drawers::listen("timetable", move || {
                let _ = tx.send_blocking(Msg::OtherDrawerOpened);
            })
            .inspect_err(|e| eprintln!("timetable-board: {e}"))
            .ok()
        };
        let drawer = Drawer::new(app, tx.clone());
        for path in watched() {
            let tx = tx.clone();
            watch(path, move || {
                let _ = tx.send_blocking(Msg::Restyle);
            });
        }
        std::mem::forget(app.hold());
        std::thread::spawn(move || connection(tx));
        glib::spawn_future_local(async move {
            let _drawers = drawers;
            while let Ok(msg) = rx.recv().await {
                drawer.handle(msg);
            }
        });
    });
    app.run_with_args::<&str>(&[])
}
