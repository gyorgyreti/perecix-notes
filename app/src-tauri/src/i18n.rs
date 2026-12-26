//! The texts shown by the Rust side (tray, right-click menu, errors) in Hungarian and English.
//! The interface's texts: `app/src/lib/i18n.ts`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Hu,
    En,
}

impl Lang {
    /// The language by the setting (`system`, `hu`, `en`); for `system` the system's.
    pub fn resolve(setting: &str) -> Self {
        match setting {
            "hu" => Lang::Hu,
            "en" => Lang::En,
            _ if sys_locale::get_locale().is_some_and(|l| l.to_lowercase().starts_with("hu")) => Lang::Hu,
            _ => Lang::En,
        }
    }
    pub fn code(self) -> &'static str {
        match self {
            Lang::Hu => "hu",
            Lang::En => "en",
        }
    }
}

const TEXTS: &[(&str, &str, &str)] = &[
    ("open", "Perecix Notes megnyitása", "Open Perecix Notes"),
    ("new", "Új cetli", "New note"),
    ("hide_all", "Minden cetli elrejtése", "Hide all notes"),
    ("arrange", "Rendezés", "Arrange"),
    ("grid", "Rács", "Grid"),
    ("color", "Szín szerint", "By colour"),
    ("cascade", "Lépcsőzetes", "Cascade"),
    ("right", "Jobb oldali oszlop", "Column on the right"),
    ("top", "Felső sor", "Row at the top"),
    ("board", "Parafatábla", "Cork board"),
    ("straighten", "Kiegyenesítés", "Straighten"),
    ("clickthrough", "Átkattintható mód", "Click-through mode"),
    ("autostart", "Indítás a rendszerrel", "Start with the system"),
    ("tab", "Fül a képernyő szélén", "Tab at the edge of the screen"),
    ("tab_name", "Perecix Notes fül", "Perecix Notes tab"),
    ("quit", "Kilépés", "Quit"),
    ("tip_hidden", "a cetlik elrejtve", "notes hidden"),
    ("tip_through", "átkattintható mód", "click-through mode"),
    ("kind", "Típus", "Type"),
    ("kind_standard", "Standard", "Standard"),
    ("kind_list", "Lista", "List"),
    ("kind_rich", "Komplex", "Complex"),
    ("kind_time", "Időpont", "Time"),
    ("remind", "Emlékeztető…", "Reminder…"),
    ("folded", "Összecsukva", "Folded"),
    ("note_color", "Szín", "Colour"),
    ("yellow", "Sárga", "Yellow"),
    ("pink", "Rózsaszín", "Pink"),
    ("green", "Zöld", "Green"),
    ("blue", "Kék", "Blue"),
    ("orange", "Narancs", "Orange"),
    ("purple", "Lila", "Purple"),
    ("rotation", "Forgatás", "Rotation"),
    ("straight", "Egyenes (0°)", "Straight (0°)"),
    ("opacity", "Átlátszóság", "Opacity"),
    ("font_size", "Betűméret", "Text size"),
    ("topmost", "Mindig felül", "Always on top"),
    ("hide", "Elrejtés", "Hide"),
    ("delete", "Törlés…", "Delete…"),
    (
        "welcome",
        "Szia! Én egy cetli vagyok.\n\nKattints rám, és írj.\nHúzz oda, ahol jó helyen vagyok.\nJobb klikk: szín, betűméret és a többi.",
        "Hi! I’m a note.\n\nClick me and write.\nDrag me where I belong.\nRight-click for colour, text size and more.",
    ),
    (
        "welcome_phone",
        "Szia! Én egy cetli vagyok.\n\nKoppints rám, és írj.\nHa sokáig nyomsz, átszínezhetsz.",
        "Hi! I’m a note.\n\nTap me and write.\nPress and hold to change my colour.",
    ),
    ("phone_done", "Kész", "Done"),
    ("phone_later", "Később", "Later"),
    ("phone_reminders", "Emlékeztetők", "Reminders"),
    ("phone_take_down", "Leveszem", "Take down"),
    ("phone_kept", "Elöl tartva", "Kept in front"),
    ("phone_empty", "Nincs cetlid. A + gombbal írhatsz egyet.", "No notes yet. Tap + to write one."),
    ("phone_pick", "Válassz egy cetlit", "Choose a note"),
    ("phone_gone", "Ez a cetli már kész. Koppints, és válassz másikat.", "This note is done. Tap to choose another."),
    ("phone_untitled", "Üres cetli", "Empty note"),
    ("e_no_client", "Ebből a változatból hiányzik a Google-kliens, ezért nem lehet bejelentkezni.", "This build has no Google client, so signing in is not possible."),
    ("e_browser", "A böngésző nem nyitható meg.", "The browser could not be opened."),
    ("e_timeout", "A bejelentkezés 5 percen belül nem fejeződött be. Próbáld újra.", "Signing in did not finish within 5 minutes. Please try again."),
    ("e_denied", "A bejelentkezést megszakítottad.", "You cancelled signing in."),
    ("e_scope", "A bejelentkezéskor a Google Drive-hozzáférést is engedélyezni kell. Próbáld újra.", "Please also allow Google Drive access when signing in. Try again."),
    ("e_login", "A Google nem fogadta el a bejelentkezést. Próbáld újra.", "Google did not accept the sign-in. Please try again."),
    ("e_keystore", "A bejelentkezés nem menthető a rendszer kulcstárába.", "The sign-in could not be saved in the system’s credential store."),
    ("e_offline", "Nincs kapcsolat a Google-lel. Később újrapróbálja.", "Can’t reach Google. It will try again later."),
    ("e_google", "A Google hibát jelzett. Később újrapróbálja.", "Google reported an error. It will try again later."),
    ("e_relogin", "A Google-bejelentkezés lejárt vagy visszavonták. Jelentkezz be újra.", "The Google sign-in has expired or was revoked. Please sign in again."),
    ("e_update_check", "A frissítés most nem ellenőrizhető.", "Can’t check for updates right now."),
    ("e_update_install", "A frissítés nem sikerült.", "The update failed."),
    ("e_update_none", "Nincs elérhető frissítés.", "No update is available."),
    ("e_autostart", "Az automatikus indítás nem állítható be.", "Starting with the system could not be changed."),
    ("signing_in", "Google-bejelentkezés folyamatban", "Signing in with Google"),
    ("web_back", "Vissza a Perecix Notesba", "Back to Perecix Notes"),
    ("web_ok", "Bejelentkeztél. Ezt a lapot bezárhatod, a cetlijeid már szinkronizálódnak.", "You’re signed in. You can close this page, your notes are already syncing."),
    ("web_fail", "A bejelentkezés nem sikerült. Zárd be ezt a lapot, és próbáld újra a Perecix Notesban.", "Signing in failed. Close this page and try again in Perecix Notes."),
];

pub fn t(lang: Lang, key: &str) -> &'static str {
    let row = TEXTS.iter().find(|r| r.0 == key);
    debug_assert!(row.is_some(), "missing text: {key}");
    row.map(|r| if lang == Lang::Hu { r.1 } else { r.2 }).unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_exists_once_in_both_languages() {
        for (i, (k, hu, en)) in TEXTS.iter().enumerate() {
            assert!(!hu.is_empty() && !en.is_empty(), "{k}");
            assert!(!TEXTS[i + 1..].iter().any(|r| r.0 == *k), "twice: {k}");
        }
    }

    #[test]
    fn every_used_key_exists() {
        let sources = [include_str!("desktop.rs"), include_str!("menus.rs"), include_str!("google.rs"), include_str!("commands.rs"), include_str!("windows.rs"), include_str!("tab.rs"), include_str!("mobile/state.rs"), include_str!("mobile/updater.rs")];
        let mut found = 0;
        for src in sources {
            for part in src.split("tr(\"").skip(1) {
                let key = part.split('"').next().unwrap();
                assert!(TEXTS.iter().any(|r| r.0 == key), "there is no such text: {key}");
                found += 1;
            }
        }
        assert!(found > 20);
        for m in notes_core::arrange::MODES {
            assert!(TEXTS.iter().any(|r| r.0 == m));
        }
    }

    #[test]
    fn language_setting() {
        assert_eq!(Lang::resolve("hu"), Lang::Hu);
        assert_eq!(Lang::resolve("en"), Lang::En);
    }
}
