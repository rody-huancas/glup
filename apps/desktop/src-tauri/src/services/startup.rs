use std::sync::Mutex;

use serde::Serialize;
use tauri::{menu::CheckMenuItem, AppHandle, Emitter, Manager, Wry};

use crate::services::{dev_build, explorer, island_window, settings};

// Passed by Windows when Glup starts with the computer: it then stays as the quiet pill.
pub const AUTOSTART_ARG: &str           = "--autostart";
pub const AUTOSTART_CHANGED_EVENT: &str = "autostart-changed";
pub const AUTOSTART_ERROR: &str         = "No pude cambiar el inicio automático";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchInfo {
    pub autostart: bool,
}

// The tray's "Abrir al encender la computadora", kept in sync with Ajustes.
#[derive(Default)]
pub struct TrayAutostart(pub Mutex<Option<CheckMenuItem<Wry>>>);

pub fn launched_by_autostart<I: IntoIterator<Item = String>>(args: I) -> bool {
    args.into_iter().any(|arg| arg == AUTOSTART_ARG)
}

pub fn launch_info() -> LaunchInfo {
    LaunchInfo { autostart: launched_by_autostart(std::env::args()) }
}

// Someone tried to open a second Glup: the running one shows its island. A second launch by Windows at
// startup is not someone asking for it; one from the Explorer brings files (gathered, see explorer).
pub fn second_launch(app: &AppHandle, args: Vec<String>) {
    if explorer::receive(app, &args) {
        return;
    }
    if launched_by_autostart(args) {
        return;
    }

    #[cfg(debug_assertions)]
    eprintln!("[glup:isla] abrir fijada: se intentó abrir otro Glup");
    island_window::request_open(app);
}

// --- The entry of Windows ---

// Where Windows keeps what it opens at sign-in, and the "off" marks of the Task Manager.
#[cfg_attr(not(windows), allow(dead_code))]
pub struct EntryKeys<'a> {
    pub run      : &'a str,
    pub approved : &'a str,
}

#[cfg(windows)]
const KEYS: EntryKeys = EntryKeys { run: dev_build::RUN_KEY, approved: dev_build::APPROVED_KEY };

// What to do with the entry so Windows opens this Glup, and only if the person wants it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repair {
    Keep,
    Write,
    Remove,
}

pub struct RepairParams<'a> {
    // What was chosen in Glup (None: never, or before it was kept).
    pub wanted  : Option<bool>,
    // The command Windows has now, and the one that opens this Glup.
    pub entry   : Option<&'a str>,
    pub command : &'a str,
}

// Uninstalling the version before (a new installer run by hand does) takes the entry out, and moving
// Glup leaves it pointing at nothing: what the person chose decides, not what was left there. An entry
// from before the choice was kept counts as chosen.
pub fn repair(params: RepairParams) -> Repair {
    match (params.wanted, params.entry) {
        (None | Some(false), None)                  => Repair::Keep,
        (Some(false), Some(_))                      => Repair::Remove,
        (_, Some(entry)) if entry == params.command => Repair::Keep,
        _                                           => Repair::Write,
    }
}

// Quoted: a user folder with spaces would otherwise be cut at the first one.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn command_of(exe: &std::path::Path) -> String {
    format!("\"{}\" {AUTOSTART_ARG}", exe.display())
}

#[cfg(windows)]
mod entry {
    use std::path::Path;

    use super::{command_of, repair, EntryKeys, Repair, RepairParams};
    use crate::services::{
        dev_build::APP_NAME,
        performance::startup::{is_enabled as mark_is_on, program_of},
        registry::{self, Root},
    };

    pub fn command(keys: &EntryKeys) -> Option<String> {
        registry::values(Root::User, keys.run).into_iter().find(|value| value.name == APP_NAME).and_then(|value| value.text)
    }

    // Windows will open it: the entry points at a program that is there and the Task Manager did not
    // turn it off.
    pub fn works(keys: &EntryKeys) -> bool {
        let mark = registry::values(Root::User, keys.approved).into_iter().find(|value| value.name == APP_NAME);
        let on   = mark_is_on(mark.as_ref().map(|value| value.data.as_slice()));
        on && command(keys).and_then(|command| program_of(&command)).is_some_and(|program| Path::new(&program).is_file())
    }

    // Asked for in Glup: the off mark of the Task Manager goes too.
    pub fn turn(keys: &EntryKeys, exe: &Path, enabled: bool) -> bool {
        if !enabled {
            return registry::delete_value(Root::User, keys.run, APP_NAME);
        }
        registry::set_text(Root::User, keys.run, APP_NAME, &command_of(exe)) && registry::delete_value(Root::User, keys.approved, APP_NAME)
    }

    // Leaves the entry as the person chose, without touching the off mark; returns the choice to keep.
    pub fn fix(keys: &EntryKeys, exe: &Path, wanted: Option<bool>) -> Option<bool> {
        let entry = command(keys);
        let right = command_of(exe);

        match repair(RepairParams { wanted, entry: entry.as_deref(), command: &right }) {
            Repair::Keep   => {}
            Repair::Write  => {
                registry::set_text(Root::User, keys.run, APP_NAME, &right);
            }
            Repair::Remove => {
                registry::delete_value(Root::User, keys.run, APP_NAME);
            }
        }
        wanted.or(entry.map(|_| true))
    }
}

// What Windows will really do, not what was saved.
#[cfg(windows)]
pub fn is_enabled(_: &AppHandle) -> bool {
    entry::works(&KEYS)
}

#[cfg(not(windows))]
pub fn is_enabled(app: &AppHandle) -> bool {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[cfg(windows)]
fn turn(_: &AppHandle, enabled: bool) -> bool {
    std::env::current_exe().is_ok_and(|exe| entry::turn(&KEYS, &exe, enabled))
}

#[cfg(not(windows))]
fn turn(app: &AppHandle, enabled: bool) -> bool {
    use tauri_plugin_autostart::ManagerExt;
    let manager = app.autolaunch();
    if enabled { manager.enable() } else { manager.disable() }.is_ok()
}

// At every start of an installed Glup: the entry opens this very program, wherever it is now.
#[cfg(windows)]
pub fn fix_entry(app: &AppHandle) {
    let Some(exe) = std::env::current_exe().ok().filter(|_| dev_build::shell_allowed()) else {
        return;
    };
    let saved  = settings::read(app).settings;
    let wanted = entry::fix(&KEYS, &exe, saved.autostart);
    if wanted != saved.autostart {
        let _ = settings::update(app, settings::Settings { autostart: wanted, ..saved });
    }
}

#[cfg(not(windows))]
pub fn fix_entry(_: &AppHandle) {}

// From the installer, before Glup opens: a new version keeps opening with Windows from the first day.
#[cfg(windows)]
pub fn fix_entry_of(exe: &std::path::Path, wanted: Option<bool>) {
    entry::fix(&KEYS, exe, wanted);
}

#[cfg(not(windows))]
pub fn fix_entry_of(_: &std::path::Path, _: Option<bool>) {}

fn sync(app: &AppHandle, enabled: bool) {
    if let Some(item) = app.state::<TrayAutostart>().0.lock().ok().and_then(|item| item.clone()) {
        let _ = item.set_checked(enabled);
    }

    let _ = app.emit(AUTOSTART_CHANGED_EVENT, enabled);
}

// Turns it on or off, keeps the choice and tells the tray and the panel the real state afterwards. A
// development build changes nothing (Windows would start target\debug at every login, or the installed
// Glup would lose its entry) unless asked.
pub fn set_enabled(app: &AppHandle, enabled: bool) -> Result<bool, String> {
    let done = !dev_build::shell_allowed() || {
        let saved = settings::read(app).settings;
        let kept  = settings::update(app, settings::Settings { autostart: Some(enabled), ..saved }).is_ok();
        turn(app, enabled) && kept
    };
    let now  = is_enabled(app);

    sync(app, now);
    if done { Ok(now) } else { Err(AUTOSTART_ERROR.to_string()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_the_autostart_launch() {
        let args = |list: &[&str]| list.iter().map(|arg| arg.to_string()).collect::<Vec<_>>();

        assert!(launched_by_autostart(args(&["glup.exe", "--autostart"])));
        assert!(!launched_by_autostart(args(&["glup.exe"])));
    }

    const COMMAND: &str = r#""C:\Glup\glup.exe" --autostart"#;

    #[test]
    fn the_choice_of_the_person_decides_the_entry() {
        let plan = |wanted, entry| repair(RepairParams { wanted, entry, command: COMMAND });

        // Taken out by an uninstall, moved, or written by a version that did not quote it.
        assert_eq!(plan(Some(true), None), Repair::Write);
        assert_eq!(plan(Some(true), Some(r#""D:\Antes\glup.exe" --autostart"#)), Repair::Write);
        assert_eq!(plan(Some(true), Some(r"C:\Glup\glup.exe --autostart")), Repair::Write);
        assert_eq!(plan(Some(true), Some(COMMAND)), Repair::Keep);

        // Never chosen: nothing is written, but an entry from before is brought up to date.
        assert_eq!(plan(None, None), Repair::Keep);
        assert_eq!(plan(None, Some(r"C:\Glup\glup.exe --autostart")), Repair::Write);

        assert_eq!(plan(Some(false), None), Repair::Keep);
        assert_eq!(plan(Some(false), Some(COMMAND)), Repair::Remove);
    }

    #[cfg(windows)]
    #[test]
    fn the_entry_follows_glup_and_respects_the_task_manager() {
        use crate::services::{dev_build::APP_NAME, performance::startup::mark, registry::{self, Root}};

        let root     = format!(r"Software\GlupPruebasInicio-{}", std::process::id());
        let run      = format!(r"{root}\Run");
        let approved = format!(r"{root}\Approved");
        let keys     = EntryKeys { run: &run, approved: &approved };
        struct Cleanup(String);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                registry::delete_tree(Root::User, &self.0);
            }
        }
        let _cleanup = Cleanup(root.clone());
        let exe      = std::env::current_exe().unwrap();

        assert_eq!(entry::fix(&keys, &exe, None), None);
        assert!(!entry::works(&keys));

        // From an older version, pointing at a folder that is gone: on the list, but nothing opens.
        registry::set_text(Root::User, &run, APP_NAME, r"C:\Ya no\glup.exe --autostart");
        assert!(!entry::works(&keys));
        assert_eq!(entry::fix(&keys, &exe, None), Some(true));
        assert_eq!(entry::command(&keys), Some(command_of(&exe)));
        assert!(entry::works(&keys));

        // An uninstall took it out: back at the next start.
        registry::delete_value(Root::User, &run, APP_NAME);
        entry::fix(&keys, &exe, Some(true));
        assert!(entry::works(&keys));

        // Turned off in the Task Manager: it stays off until asked for again in Glup.
        registry::set_binary(Root::User, &approved, APP_NAME, &mark(false, 1));
        entry::fix(&keys, &exe, Some(true));
        assert!(!entry::works(&keys));
        assert!(entry::turn(&keys, &exe, true));
        assert!(entry::works(&keys));

        assert!(entry::turn(&keys, &exe, false));
        assert_eq!(entry::command(&keys), None);
    }
}
