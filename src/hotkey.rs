//! Global shortcut Ctrl+Shift+Space: shows or hides Anti Sun from anywhere
//! (the Windows counterpart of the original's global hotkey).

use std::sync::atomic::{AtomicBool, Ordering};

static TOGGLE: AtomicBool = AtomicBool::new(false);

pub fn take_toggle() -> bool {
    TOGGLE.swap(false, Ordering::SeqCst)
}

pub fn init(ctx: &eframe::egui::Context) {
    use global_hotkey::{
        hotkey::{Code, HotKey, Modifiers},
        GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    };
    let Ok(manager) = GlobalHotKeyManager::new() else { return };
    let hk = HotKey::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Space);
    if manager.register(hk).is_err() {
        return;
    }
    // the manager must live as long as the program
    Box::leak(Box::new(manager));
    let ctx = ctx.clone();
    GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
        if e.state == HotKeyState::Pressed {
            TOGGLE.store(true, Ordering::SeqCst);
            ctx.request_repaint();
        }
    }));
}
