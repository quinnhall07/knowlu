#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{Listener, Manager};
use tauri_plugin_window_state::{StateFlags, WindowExt};
use knowlu::{account, commands, grades, lms_link, mail, onboarding, open_folder, profiles, registrar, report, scheduler, state::{app_data_root, resolve_vault, ConsoleState}, tray, week};

/// A missing/bad vault is fatal before any window exists, so it has to reach the user some way
/// other than a console that may not be attached (the exe carries `windows_subsystem = "windows"`
/// in release) — hence the `MessageBoxW`, not just the `eprintln!`.
fn fatal(msg: &str) -> ! {
    eprintln!("Knowlu: {msg}");
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
        use windows::core::PCWSTR;
        let text: Vec<u16> = msg.encode_utf16().chain(std::iter::once(0)).collect();
        let title: Vec<u16> = "Knowlu".encode_utf16().chain(std::iter::once(0)).collect();
        MessageBoxW(None, PCWSTR(text.as_ptr()), PCWSTR(title.as_ptr()), MB_OK | MB_ICONERROR);
    }
    std::process::exit(2)
}

/// v0.4.0 window chrome (note §3, B1, N2): every window-state flag but the frame and the
/// visibility. The plugin's defaults restore `decorated`, so a saved `"decorated": true` would put a
/// native bar over the drawn one, and its VISIBLE restore would show `main` before WebView2 has
/// painted. The frame is always the config's (`decorations: false`); Rust shows the window. Written
/// with `difference` because bitflags' `&` and `!` are not `const`. `MAXIMIZED` stays, and the plugin
/// applies it with `ShowWindow(SW_MAXIMIZE)`, which shows a hidden window: so both builders skip the
/// initial state of `main` and of the hidden windows (`grades::WINDOW`, `mail::WINDOW`), and nothing
/// the plugin restores at creation shows a window built hidden (review I1; `show_main` restores
/// `main` itself, just before it shows it). `mail::POPUP` is built visible, focused and on top, and
/// is skipped for its own reason: it keeps the size the site asks for, and a popup saved maximized
/// would cover the screen. `app/tests/window_chrome.rs` fails on any window built with `.visible(`
/// not `true` whose label is missing here.
const FLAGS: StateFlags = StateFlags::all().difference(StateFlags::DECORATIONS).difference(StateFlags::VISIBLE);

/// `show_main` runs once per process. The two builders are two processes (each ends in
/// `process::exit`), so one flag serves both.
static MAIN_SHOWN: AtomicBool = AtomicBool::new(false);

/// The one show path (note §3, N2, N9): restore `main`'s saved size, position and maximized state,
/// maximize when the monitor's work area is smaller than the window (D6), set the Windows 11 border
/// to none (N8), then show and focus. Called only on the main thread (`show_main_triggers`), where
/// every window call below runs at once instead of waiting on the event loop. The window-state
/// plugin skips `main` at creation (`skip_initial_state`), so nothing shows it earlier.
fn show_main(app: &tauri::AppHandle) {
    let Some(w) = app.get_webview_window("main") else { return };
    if MAIN_SHOWN.swap(true, Ordering::SeqCst) { return; }
    let _ = w.restore_state(FLAGS);
    if !w.is_maximized().unwrap_or(false) {
        if let (Ok(Some(m)), Ok(size)) = (w.current_monitor(), w.outer_size()) {
            let area = m.work_area().size;
            if area.width < size.width || area.height < size.height { let _ = w.maximize(); }
        }
    }
    // tauri's `hwnd()` is windows 0.61's `HWND`; the app's `windows` is 0.62, so the handle crosses
    // as its raw pointer (N8). On Windows 10 the attribute does not exist, the call fails quietly
    // and the border stays.
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE};
        if let Ok(h) = w.hwnd() {
            let none: u32 = DWMWA_COLOR_NONE;
            unsafe {
                let _ = DwmSetWindowAttribute(HWND(h.0), DWMWA_BORDER_COLOR, (&none as *const u32).cast(), std::mem::size_of::<u32>() as u32);
            }
        }
    }
    let _ = w.show();
    let _ = w.set_focus();
}

/// The two triggers of `show_main`, registered in both builders' setup: the page's `ui-ready`
/// event (emitted by `boot.js` after first paint; listened for in Rust, so no command is added),
/// and a 3 s timer, so a script error can never leave an invisible app. Each hands `show_main` to
/// the main thread and returns: the timer sleeps on its own thread, never on the event loop.
fn show_main_triggers(app: &tauri::AppHandle) {
    let h = app.clone();
    app.listen("ui-ready", move |_| {
        let h2 = h.clone();
        let _ = h.run_on_main_thread(move || show_main(&h2));
    });
    let h = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(3));
        let h2 = h.clone();
        let _ = h.run_on_main_thread(move || show_main(&h2));
    });
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let vault_arg = args.iter().position(|a| a == "--vault").and_then(|i| args.get(i + 1)).cloned();

    // R-P4a-1: a relaunch for a profile switch waits, bounded, for the process that spawned it to
    // exit — `tauri-plugin-single-instance` is keyed on the app identifier, so registering before
    // the parent is gone gets THIS window killed instead of the old one. Bounded at 10 s; past
    // that the launch goes ahead anyway and the plugin closes whichever loses.
    if let Some(pid) = args.iter().position(|a| a == "--after-pid").and_then(|i| args.get(i + 1)).and_then(|s| s.parse::<u32>().ok()) {
        profiles::wait_for_pid_gone(pid, std::time::Duration::from_secs(10));
    }

    // Hidden manual-test path (Knowlu plan 1, Task 12): one scheduler slot, synchronously, no
    // window and no tray, summary as JSON on stdout. It is never reached by a normal launch, it
    // always carries `--vault`, and a bad one there IS fatal — nobody is watching a window.
    if args.iter().any(|a| a == "--run-slot-once") {
        let cwd = std::env::current_dir().unwrap_or_default();
        let vault = match resolve_vault(vault_arg.as_deref(), &cwd) { Ok(v) => v, Err(msg) => fatal(&msg) };
        let data = std::env::temp_dir().join("knowlu-run-slot-once-appdata");
        let cs = ConsoleState::open(vault, data);
        let sch = scheduler::Scheduler::default();
        let summary = scheduler::run_slot_inner(&cs, &sch, None, false);
        println!("{}", serde_json::to_string(&summary).unwrap_or_default());
        let code = if summary.reason.is_some() { 2 } else if summary.ok { 0 } else { 1 };
        std::process::exit(code);
    }

    // F14, and it must run before anything creates the new root: the fold moves only the app's own
    // flat files into `knowlu\profiles\<id>\` (R-P4a-28) and uses the raw `--vault` argument, if any,
    // as the hint for the one-entry registry it writes. Whatever it
    // could not do is printed here rather than swallowed (review round 1, IMPORTANT 2) — the same
    // `Knowlu: <text>` shape `ConsoleState::open` uses for a settings file it could not read.
    if let Some(base) = std::env::var("LOCALAPPDATA").ok().filter(|s| !s.is_empty()) {
        if let Some(m) = profiles::migrate_flat_layout(std::path::Path::new(&base), vault_arg.as_deref().map(std::path::Path::new)) {
            for e in &m.errors { eprintln!("Knowlu: {e}"); }
        }
    }
    let root = match app_data_root() { Some(r) => r, None => std::env::temp_dir().join("knowlu") };

    // `--pick` forces the picker whatever the registry holds: it is how *Switch profile…* in the
    // settings overlay gets back to the chooser with one profile registered, or none (R-P4a-15).
    let launch = if args.iter().any(|a| a == "--pick") {
        match profiles::load(&root) { Ok(ps) => profiles::Launch::Pick(ps), Err(e) => profiles::Launch::Broken(e) }
    } else {
        profiles::resolve_launch(&root, vault_arg.as_deref().map(std::path::Path::new))
    };
    match launch {
        // S2: the profile is registered only AFTER the vault has been validated — a `--vault` typo
        // must not leave a broken entry in `profiles.json` that the picker then offers forever.
        profiles::Launch::Open(p) => run_console(p, root),
        profiles::Launch::Onboard => run_shell(root, "wizard", Vec::new()),
        profiles::Launch::Pick(ps) => run_shell(root, "picker", ps),
        // A registry that exists and cannot be read stops the launch dead (review round 1,
        // IMPORTANT 3). Every other outcome would eventually call `register`, which rewrites the
        // file — so treating an unreadable registry as an empty one silently deletes every profile
        // on the machine. Nothing is written; the user is told which file and why.
        profiles::Launch::Broken(e) => fatal(&format!(
            "{e}\n\nKnowlu will not rewrite a profile registry it cannot read, because that would lose every profile on this machine. Repair or move that file, then start Knowlu again."
        )),
    }
}

/// The vault-less shell: the same window and the same page, no `ConsoleState`, no tray, no
/// scheduler, no autostart registration — none of those has a vault to point at yet. It ends by
/// relaunching into `run_console` (`open_profile` / `finish_onboarding`), never by managing a
/// `ConsoleState` after the fact.
fn run_shell(root: std::path::PathBuf, mode: &'static str, ps: Vec<profiles::Profile>) -> ! {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| { if let Some(w) = app.get_webview_window("main") { let _ = w.show(); let _ = w.set_focus(); } }))
        .plugin(tauri_plugin_window_state::Builder::default().with_state_flags(FLAGS).skip_initial_state("main").skip_initial_state(grades::WINDOW).skip_initial_state(mail::WINDOW).skip_initial_state(mail::POPUP).build())
        .setup(move |app| {
            app.manage(onboarding::Onboarding { root, mode, profiles: std::sync::Mutex::new(ps) });
            // R-C1-40 (I1b): the app holds the sign-in window's session directory, so wiping it does
            // not depend on the page remembering to ask. Nothing else reads this state.
            app.manage(lms_link::LmsSession::default());
            // v0.4.0 (note §3, N2): the wizard and picker run in `main` too, so this builder shows it
            // the same way.
            show_main_triggers(app.handle());
            Ok(())
        })
        // …and the window's own close button ends a capture just as `close_lms_window` does.
        // `Destroyed`, not `CloseRequested`: the wipe wants the webview gone before it starts.
        // Scoped to the sign-in window's label — every other window this builder makes is the
        // wizard's own and is not a campus session.
        .on_window_event(|w, e| {
            if w.label() == lms_link::WINDOW && matches!(e, tauri::WindowEvent::Destroyed) {
                lms_link::wipe_session(w.app_handle());
            }
        })
        .invoke_handler(tauri::generate_handler![onboarding::launch_state, onboarding::pick_folder, onboarding::pick_file, onboarding::adopt_vault, onboarding::open_profile, onboarding::create_vault, onboarding::restore_vault, onboarding::apply_profile_settings, onboarding::store_credentials, onboarding::retarget_credentials, onboarding::finish_onboarding, account::google_sign_in, account::send_magic_link, account::verify_email_code, account::sign_out, account::open_policy, account::entitlement_now, account::open_checkout, account::checkout_offer, account::google_connect_url, account::google_connected, account::open_external, lms_link::open_lms_window, lms_link::capture_calendar_link, lms_link::capture_courses, lms_link::paste_calendar_link, lms_link::close_lms_window, onboarding::discover_coursework, onboarding::timezone_for_state, onboarding::campus_search])
        .build(tauri::generate_context!())
        .expect("Knowlu: failed to start the Tauri runtime")
        // A session still open when the shell exits goes with it (R-C1-40, I1b). Anything this
        // cannot finish in time is swept by the next launch's `open_lms_window`.
        .run(|app, event| { if matches!(event, tauri::RunEvent::Exit) { lms_link::wipe_session_on_exit(app); } });
    std::process::exit(0)
}

/// The console over one profile. `resolve_vault` runs HERE, so a registered profile whose folder
/// has since been deleted never panics — and the registry is only touched once that has passed (S2).
///
/// **An unopenable vault falls back to the picker** (final review, I1). A moved, renamed or deleted
/// vault folder used to end the launch at a message box: the friend whose vault lives on a USB stick
/// they had not plugged in could not reach their other profile, and could not repair this one,
/// because the only window Knowlu was ever going to show was the error. `profiles::fallback_shell`
/// decides it — the picker whenever a profile is registered — and the fatal stays for the case where
/// there is nothing to pick from.
fn run_console(p: profiles::Profile, root: std::path::PathBuf) -> ! {
    let cwd = std::env::current_dir().unwrap_or_default();
    // A vault path that is not valid UTF-8 must NOT fall through to `resolve_vault(None, cwd)`,
    // which would quietly open whatever vault the current directory happens to be — a different
    // person's notes, on a shared machine (review round 1, minor). `to_str()` failing is fatal.
    let Some(arg) = p.vault.to_str() else {
        fatal(&format!("vault path is not valid UTF-8, so Knowlu cannot open it: {}", p.vault.display()))
    };
    let vault = match resolve_vault(Some(arg), &cwd) {
        Ok(v) => v,
        Err(msg) => match profiles::fallback_shell(&root) {
            Some(ps) => { eprintln!("Knowlu: {msg}"); run_shell(root, "picker", ps) }
            None => fatal(&msg),
        },
    };
    // The registry write is refused, loudly, when the registry is unreadable (IMPORTANT 3).
    if let Err(e) = profiles::register(&root, &p.name, &vault) { fatal(&e); }
    let data_dir = profiles::profile_dir(&root, &p.id);
    // `Box::leak` because `tauri_plugin_autostart` wants `&'static str` for the arguments it
    // registers — unchanged from today, and the reason autostart relaunches THIS profile.
    let vault_str: &'static str = Box::leak(vault.to_string_lossy().into_owned().into_boxed_str());
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| { if let Some(w) = app.get_webview_window("main") { let _ = w.show(); let _ = w.set_focus(); } }))
        .plugin(tauri_plugin_window_state::Builder::default().with_state_flags(FLAGS).skip_initial_state("main").skip_initial_state(grades::WINDOW).skip_initial_state(mail::WINDOW).skip_initial_state(mail::POPUP).build())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--vault", vault_str])))
        // Plan 4a Task 8's key-gated step, and **on this builder only**: `run_shell` has no vault,
        // no tray, no slot to defer an install to and no window that should be offering one. The
        // plugin's `setup` deserializes `plugins.updater` from `tauri.conf.json` at startup and
        // `pubkey` has no serde default, so this line and that config block are one commit
        // (R-P4a-13) — registering without it does not fail a test, it fails the launch.
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(move |app| {
            let cs = ConsoleState::open(vault.clone(), data_dir.clone());
            let autostart = cs.settings.lock().unwrap().autostart;
            app.manage(cs);
            app.manage(scheduler::Scheduler::default());
            // Plan 4a Task 8, and BEFORE `tray::build`: the tray stashes its *Restart to update*
            // item in here, and `try_state` would find nothing if this came after.
            app.manage(knowlu::updates::Updates::default());
            // Phase 3: the registrar's sign-in window is `lms_link`'s, so the console holds its
            // session directory as the wizard does.
            app.manage(lms_link::LmsSession::default());
            tray::build(app.handle())?;
            use tauri_plugin_autostart::ManagerExt;
            let al = app.autolaunch();
            if autostart { let _ = al.enable(); } else { let _ = al.disable(); }
            // H4 (email plan): the mail launch sweep, retried profile deletes and an open backfill's
            // resume, on its own thread. After `manage(cs)` (it reads `ConsoleState`) and before the
            // scheduler, so a slot never meets a leftover `mail-setup`.
            knowlu::mail::live::on_start(app.handle());
            // The scheduler's tick and housekeeping threads (Task 12) — inert unless
            // `config/runners.yaml`'s `local` entry says `scheduler: app`.
            scheduler::spawn(app.handle().clone());
            // v0.4.0 (note §3, N2, N9): `main` starts hidden; this shows it after first paint, or at 3 s.
            show_main_triggers(app.handle());
            Ok(())
        })
        // Closing the console window hides it to the tray instead of ending the process — Knowlu
        // keeps running so the scheduler (Task 12) can still fire. Quit is the tray's job. Only
        // `main` hides: the grades sign-in window (`lms-grades`) closes for real when the student
        // closes it early (grades spec §4), and its kept session is never wiped here. The
        // registrar's sign-in window (`lms_link::WINDOW`, `lms-signin`) is a campus session: it
        // closes for real, and its throwaway directory is wiped on `Destroyed` (phase 3, R4-f).
        .on_window_event(|w, e| {
            if w.label() == lms_link::WINDOW {
                if matches!(e, tauri::WindowEvent::Destroyed) { lms_link::wipe_session(w.app_handle()); }
            } else if w.label() == "main" {
                if let tauri::WindowEvent::CloseRequested { api, .. } = e { api.prevent_close(); let _ = w.hide(); }
            }
        })
        .invoke_handler(tauri::generate_handler![commands::state, commands::note, commands::mark_seen, commands::ui_event, commands::set_fields, commands::create_task, commands::delete_note, commands::remove_lane_date, commands::decide, commands::answer_card, week::commitment_proposals, week::commitments_confirm, week::your_week, week::preview_window, registrar::open_registrar_window, registrar::capture_registrar, registrar::close_registrar_window, commands::close_info, commands::open_issue, commands::resolve_issue, commands::set_body, commands::profile, commands::set_preferences, commands::set_interests, commands::dropped_events, commands::source_reads, commands::update_times, commands::set_update_times, commands::export_vault, commands::closed_tasks, commands::sync, commands::backup_now, commands::get_settings, commands::set_settings, commands::set_profile_name, commands::copy_diagnostics, commands::copy_text, commands::settings_context, open_folder::open_vault_folder, commands::switch_profile, commands::check_for_updates, commands::install_update, onboarding::launch_state, onboarding::pick_folder, onboarding::pick_file, account::google_sign_in, account::send_magic_link, account::verify_email_code, account::sign_out, account::open_policy, account::entitlement_now, account::open_checkout, account::checkout_offer, account::account_status, account::open_portal, account::attach_account, account::delete_my_data, account::google_status, account::google_connect, account::google_disconnect, account::privacy_status, account::accept_privacy, report::report_preview, report::report_send, grades::grades_status, grades::grades_connect, grades::grades_refresh, grades::grades_forget, mail::mail_status, mail::mail_setup_start, mail::mail_setup_progress, mail::mail_setup_answer, mail::mail_setup_stop, mail::mail_sign_in, mail::mail_disconnect, mail::mail_rotate, mail::mail_keep_session, mail::mail_applied])
        .build(tauri::generate_context!())
        .expect("Knowlu: failed to start the Tauri runtime")
        // A sign-in session still open when the console exits goes with it (phase 3, R4-f).
        .run(|app, event| { if matches!(event, tauri::RunEvent::Exit) { lms_link::wipe_session_on_exit(app); } });
    std::process::exit(0)
}
