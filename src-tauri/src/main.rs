//! The Windows shell: one window, the notification area and system messages.
//! Everything else lives in `everpane-core`.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use everpane_core::{api::{App, OpenAs}, gmail::Endpoints, perf, Error};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{atomic::{AtomicBool, Ordering}, Arc};
use tauri::{
    ipc::Response,
    menu::{Menu, MenuItem},
    tray::{MouseButton, TrayIconBuilder, TrayIconEvent},
    window::{Color, Effect, EffectsBuilder},
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, RunEvent, State, Theme, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_notification::NotificationExt;

type Core = Arc<App>;
const BACKGROUND: &str = "--background";
/// Whether the open window was made see-through for the Windows material.
static GLASS: AtomicBool = AtomicBool::new(false);
/// The material follows the Everpane theme, not the Windows one.
/// Clear glass shows what lies behind the window, softly blurred by Windows. Quiet
/// glass only takes on a little of the wallpaper colour.
fn material(theme: &str, quiet: bool) -> tauri::utils::config::WindowEffectsConfig { EffectsBuilder::new().effect(if !quiet { Effect::Acrylic } else if theme == "light" { Effect::MicaLight } else { Effect::MicaDark }).build() }
/// What Windows paints before the interface does. Behind glass this must be black,
/// which counts as fully see-through there; the default would be white. The solid
/// colours are `--base` in tokens.css.
fn backdrop(theme: &str, glass: bool) -> Color {
    if glass { Color(0, 0, 0, 0) } else if theme == "light" { Color(0xe9, 0xeb, 0xf5, 255) } else { Color(0x14, 0x15, 0x1f, 255) }
}

/// Work runs outside the interface thread, so the window never freezes.
async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Result<T, Error> + Send + 'static) -> Result<T, Error> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|_| Error::new("internal", "This action stopped unexpectedly. Your saved data is not affected."))?
}
#[tauri::command]
async fn api(core: State<'_, Core>, name: String, args: Value) -> Result<Value, Error> {
    let c = core.inner().clone();
    blocking(move || c.call(&name, &args)).await
}
#[tauri::command]
async fn picture(core: State<'_, Core>, path: Option<PathBuf>, max: u32) -> Result<Response, Error> {
    let c = core.inner().clone();
    blocking(move || c.picture(path.as_deref(), max)).await.map(Response::new)
}
/// Called once the first screen is drawn. Returns the measured start time.
#[tauri::command]
fn ready(window: WebviewWindow) -> u64 {
    let ms = perf::process_age_ms();
    let _ = window.show();
    let _ = window.set_focus();
    ms
}
#[tauri::command]
fn set_theme(window: WebviewWindow, theme: String, quiet: bool) {
    let _ = window.set_theme(Some(if theme == "light" { Theme::Light } else { Theme::Dark }));
    if GLASS.load(Ordering::Relaxed) { let _ = window.set_effects(material(&theme, quiet)); restate_active(&window); std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_millis(400)); restate_active(&window); }); } else { let _ = window.set_background_color(Some(backdrop(&theme, false))); }
}
/// Repainting for a new theme can leave Windows believing that the window is not in use,
/// and then the glass loses its view of the desktop. This tells Windows what is true.
fn restate_active(w: &WebviewWindow) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{DefWindowProcW, GetForegroundWindow, WM_NCACTIVATE};
    let Ok(h) = w.hwnd() else { return };
    let h = h.0 as isize;
    // SAFETY: a plain message for Everpane's own window, on the thread the window belongs to.
    let _ = w.run_on_main_thread(move || unsafe { let h = h as windows_sys::Win32::Foundation::HWND; DefWindowProcW(h, WM_NCACTIVATE, (GetForegroundWindow() == h) as usize, -1); });
}
#[tauri::command]
fn autostart(app: AppHandle, on: Option<bool>) -> Result<bool, Error> {
    let a = app.autolaunch();
    let changed = match on { Some(true) => a.enable(), Some(false) if a.is_enabled().unwrap_or(false) => a.disable(), _ => Ok(()) };
    changed.map_err(|_| Error::new("system", "Windows did not accept the change."))?;
    Ok(a.is_enabled().unwrap_or(false))
}
#[tauri::command]
fn usage() -> Value { json!(perf::usage()) }

fn open_window(app: &AppHandle) -> tauri::Result<()> {
    app.remove_tray_by_id("everpane");
    if let Some(w) = app.get_webview_window("main") {
        w.unminimize()?;
        w.show()?;
        return w.set_focus();
    }
    let core = app.state::<Core>();
    let theme = if core.setting("theme") == "light" { "light" } else { "dark" };
    let mica = perf::windows_build() >= 22_000 && core.setting("reduced_effects") != json!(true);
    let first = json!({"theme": theme, "mica": mica, "version": env!("CARGO_PKG_VERSION")});
    let mut b = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
        .title("Everpane").inner_size(1240.0, 800.0).min_inner_size(860.0, 560.0).center()
        .decorations(false).shadow(true).transparent(mica).background_color(backdrop(theme, mica)).visible(false)
        .theme(Some(if theme == "light" { Theme::Light } else { Theme::Dark }))
        .initialization_script(format!("window.__EVERPANE__={first}"));
    GLASS.store(mica, Ordering::Relaxed);
    if mica { b = b.effects(material(theme, core.setting("glass") == "soft")); }
    let w = b.build()?;
    // Reopen where the user left it, if that place is still on a screen.
    let s = core.setting("window");
    if let (Some(x), Some(y), Some(width), Some(height)) = (s["x"].as_i64(), s["y"].as_i64(), s["w"].as_u64(), s["h"].as_u64()) {
        let on_screen = w.available_monitors()?.iter().any(|m| {
            let (p, z) = (m.position(), m.size());
            x + 80 >= p.x as i64 && x + 80 < p.x as i64 + z.width as i64 && y >= p.y as i64 - 8 && y + 40 < p.y as i64 + z.height as i64
        });
        if on_screen { w.set_size(PhysicalSize::new(width as u32, height as u32))?; w.set_position(PhysicalPosition::new(x as i32, y as i32))?; }
        if s["max"] == json!(true) { w.maximize()?; }
    }
    // The interface shows the window when it is ready. If that ever fails, an
    // empty window with a message is still better than none.
    let late = w.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(8));
        if !late.is_visible().unwrap_or(true) { let _ = late.show(); }
    });
    let win = w.clone();
    let small = AtomicBool::new(false);
    w.on_window_event(move |e| match e {
        WindowEvent::CloseRequested { .. } => remember(&win),
        WindowEvent::Resized(_) => {
            let now = win.is_minimized().unwrap_or(false);
            if small.swap(now, Ordering::Relaxed) != now { resting(&win, now); }
        }
        _ => {}
    });
    Ok(())
}

/// While minimized, the interface is told that nobody sees it, so it stops drawing,
/// and WebView2 is asked to give back memory it can rebuild.
fn resting(w: &WebviewWindow, low: bool) {
    let _ = w.with_webview(move |v| {
        use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW as LOW, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL as NORMAL};
        use windows_core::Interface;
        // SAFETY: called on the window's own thread with a live controller. Older
        // WebView2 versions lack this interface; then nothing happens.
        unsafe {
            let _ = v.controller().SetIsVisible(!low);
            if let Ok(w) = v.controller().CoreWebView2().and_then(|c| c.cast::<ICoreWebView2_19>()) { let _ = w.SetMemoryUsageTargetLevel(if low { LOW } else { NORMAL }); }
        }
    });
}

fn remember(w: &WebviewWindow) {
    let core = w.state::<Core>();
    let max = w.is_maximized().unwrap_or(false);
    let mut s = core.setting("window");
    if !max && !w.is_minimized().unwrap_or(false) && !w.is_fullscreen().unwrap_or(false) {
        if let (Ok(p), Ok(z)) = (w.outer_position(), w.inner_size()) { s = json!({"x": p.x, "y": p.y, "w": z.width, "h": z.height}); }
    }
    if !s.is_object() { s = json!({}); }
    s["max"] = json!(max);
    let _ = core.call("setting.set", &json!({"key": "window", "value": s}));
}

fn show_tray(app: &AppHandle) -> tauri::Result<()> {
    if app.tray_by_id("everpane").is_some() { return Ok(()); }
    let menu = Menu::with_items(app, &[&MenuItem::with_id(app, "open", "Open Everpane", true, None::<&str>)?, &MenuItem::with_id(app, "quit", "Quit Everpane (reminders stop)", true, None::<&str>)?])?;
    let mut t = TrayIconBuilder::with_id("everpane").tooltip("Everpane reminders are active").menu(&menu).show_menu_on_left_click(false)
        .on_menu_event(|app, e| if e.id() == "open" { let _ = open_window(app); } else { app.exit(0) })
        .on_tray_icon_event(|t, e| if let TrayIconEvent::Click { button: MouseButton::Left, .. } = e { let _ = open_window(t.app_handle()); });
    if let Some(i) = app.default_window_icon() { t = t.icon(i.clone()); }
    t.build(app)?;
    Ok(())
}

fn endpoints() -> Endpoints {
    #[cfg(feature = "simulator")]
    {
        let fake = Box::leak(Box::new(everpane_core::gmail::fake::Fake::start()));
        fake.sample_mailbox();
        return fake.endpoints();
    }
    #[cfg(not(feature = "simulator"))]
    Endpoints::default()
}

fn main() {
    let background = std::env::args().any(|a| a == BACKGROUND);
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| if !args.iter().any(|a| a == BACKGROUND) { let _ = open_window(app); }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec![BACKGROUND])))
        .invoke_handler(tauri::generate_handler![api, picture, ready, set_theme, autostart, usage])
        .setup(move |app| {
            let h = app.handle().clone();
            let (dir, vault) = if cfg!(feature = "simulator") {
                (std::env::var_os("EVERPANE_TEST_DIR").map(PathBuf::from).unwrap_or(std::env::temp_dir().join("everpane-simulator")), "simulator-".to_string())
            } else {
                // A build with another identifier keeps its sign-ins apart as well.
                let id = &app.config().identifier;
                (app.path().app_local_data_dir()?.join("data"), if id == "app.everpane.desktop" { String::new() } else { format!("{id}-") })
            };
            let emit = Box::new(move |name: &str, v: Value| {
                if name == "reminder" {
                    let _ = h.notification().builder().title(v["title"].as_str().unwrap_or("Reminder")).body(v["body"].as_str().unwrap_or_default()).show();
                }
                let _ = h.emit(name, v);
            });
            let open = Box::new(|what: &str, how: OpenAs| -> everpane_core::Result<()> {
                let r = match how { OpenAs::Web => tauri_plugin_opener::open_url(what, None::<&str>), OpenAs::Reveal => tauri_plugin_opener::reveal_item_in_dir(what), OpenAs::File => tauri_plugin_opener::open_path(what, None::<&str>) };
                r.map_err(|_| Error::new("system", if how == OpenAs::File { "Windows has no program for this kind of file." } else { "Windows could not open this." }))
            });
            let core = Arc::new(App::open(dir, &vault, endpoints(), emit, open)?);
            app.manage(core.clone());
            let c = core.clone();
            std::thread::Builder::new().name("reminders".into()).spawn(move || c.run_scheduler())?;
            if background { show_tray(app.handle())?; } else {
                open_window(app.handle())?;
                std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_secs(3)); let _ = core.daily(); });
            }
            Ok(())
        })
        .build(tauri::generate_context!());
    let app = match app {
        Ok(a) => a,
        Err(e) => { perf::message("Everpane could not start", &format!("{e}\n\nYour data was not changed.")); std::process::exit(1); }
    };
    app.run(move |app, e| if let RunEvent::ExitRequested { api, code, .. } = e {
        let core = app.state::<Core>();
        // Closing the window ends Everpane, unless a reminder still needs it.
        if code.is_none() && (background || (core.setting("keep_reminders") != json!(false) && core.has_reminders())) {
            api.prevent_exit();
            let _ = show_tray(app);
        } else { core.stop_all(); }
    });
}
