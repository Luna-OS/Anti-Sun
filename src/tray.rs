use std::sync::atomic::{AtomicBool, Ordering};
use eframe::egui;
use tray_icon::{menu::{Menu, MenuItem}, Icon, TrayIcon, TrayIconBuilder, TrayIconEvent, menu::MenuEvent};

static OPEN: AtomicBool = AtomicBool::new(false);
static QUIT: AtomicBool = AtomicBool::new(false);
static CTX: std::sync::OnceLock<egui::Context> = std::sync::OnceLock::new();
static OPEN_ID: std::sync::OnceLock<tray_icon::menu::MenuId> = std::sync::OnceLock::new();
static QUIT_ID: std::sync::OnceLock<tray_icon::menu::MenuId> = std::sync::OnceLock::new();


pub fn init(rgba: Vec<u8>, size: u32, ctx: egui::Context) -> Result<(), String> {
    let _ = CTX.set(ctx);
    let menu = Menu::new();
    let open = MenuItem::new("Öffnen", true, None);
    let quit = MenuItem::new("Beenden", true, None);
    OPEN_ID.set(open.id().clone()).ok();
    QUIT_ID.set(quit.id().clone()).ok();
    menu.append(&open).map_err(|e| e.to_string())?;
    menu.append(&quit).map_err(|e| e.to_string())?;
    let icon = Icon::from_rgba(rgba, size, size).map_err(|e| e.to_string())?;
    let tray = TrayIconBuilder::new().with_menu(Box::new(menu)).with_icon(icon).with_tooltip("Anti Sun").build().map_err(|e| e.to_string())?;
    let _tray_lifetime = Box::leak(Box::new(tray));
    MenuEvent::set_event_handler(Some(|event: MenuEvent| {
        if OPEN_ID.get() == Some(&event.id) { OPEN.store(true, Ordering::SeqCst); if let Some(ctx) = CTX.get() { ctx.request_repaint(); } }
        if QUIT_ID.get() == Some(&event.id) { println!("Beenden angeklickt"); QUIT.store(true, Ordering::SeqCst); println!("Quit-Flag gesetzt"); if let Some(ctx) = CTX.get() { ctx.request_repaint(); } }
    }));
    TrayIconEvent::set_event_handler(Some(|event: TrayIconEvent| {
        if matches!(event, TrayIconEvent::Click { button: tray_icon::MouseButton::Left, .. } | TrayIconEvent::DoubleClick { button: tray_icon::MouseButton::Left, .. }) {
            OPEN.store(true, Ordering::SeqCst);
            if let Some(ctx) = CTX.get() { ctx.request_repaint(); }
            println!("Linksklick");
        }
    }));
    Ok(())
}
pub fn take_open() -> bool { OPEN.swap(false, Ordering::SeqCst) }
pub fn take_quit() -> bool { QUIT.load(Ordering::SeqCst) }
pub fn quitting() -> bool { QUIT.load(Ordering::SeqCst) }
