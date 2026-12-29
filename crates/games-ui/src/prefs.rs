//! Preferenze salvate tra un avvio e l'altro (`chiave=valore`). Ogni problema di
//! lettura o scrittura lascia i valori predefiniti, senza fermare il programma.
use crate::i18n::Lang;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// `None` = mai scelto: si usa il valore predefinito (per la lingua, quella di sistema).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Prefs {
    pub dark: Option<bool>,
    pub lang: Option<Lang>,
}

/// `$XDG_CONFIG_HOME/giochi-da-tavolo/config.txt`, oppure sotto `~/.config`.
pub fn config_path() -> Option<PathBuf> {
    path_from(std::env::var_os("XDG_CONFIG_HOME"), std::env::var_os("HOME"))
}

/// Secondo lo standard XDG i percorsi vuoti o relativi vanno ignorati.
fn path_from(xdg: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
    let absolute = |v: OsString| Some(PathBuf::from(v)).filter(|p| p.is_absolute());
    let base = xdg.and_then(absolute).or_else(|| home.and_then(absolute).map(|h| h.join(".config")))?;
    Some(base.join("giochi-da-tavolo").join("config.txt"))
}

impl Prefs {
    /// Le righe sconosciute o errate vengono ignorate, quelle valide restano.
    fn parse(text: &str) -> Prefs {
        let mut prefs = Prefs::default();
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            match (key.trim(), value.trim()) {
                ("theme", "dark") => prefs.dark = Some(true),
                ("theme", "light") => prefs.dark = Some(false),
                ("lang", code) => prefs.lang = Lang::ALL.into_iter().find(|l| l.code() == code).or(prefs.lang),
                _ => {}
            }
        }
        prefs
    }

    fn to_text(self) -> String {
        let mut text = String::new();
        if let Some(dark) = self.dark {
            text += if dark { "theme=dark\n" } else { "theme=light\n" };
        }
        if let Some(lang) = self.lang {
            text += &format!("lang={}\n", lang.code());
        }
        text
    }

    pub fn load(path: &Path) -> Prefs {
        // solo file normali: una FIFO bloccherebbe l'avvio
        if !path.is_file() {
            return Prefs::default();
        }
        std::fs::read_to_string(path).map_or_else(|_| Prefs::default(), |text| Prefs::parse(&text))
    }

    /// Scrive un file temporaneo e lo rinomina, per non lasciare mai un file a metà.
    pub fn save(self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let temp = path.with_extension(format!("tmp{}", std::process::id()));
        let result = std::fs::write(&temp, self.to_text()).and_then(|()| std::fs::rename(&temp, path));
        if result.is_err() {
            let _ = std::fs::remove_file(&temp);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percorso_xdg_con_ripiego_su_home() {
        let os = |s: &str| Some(OsString::from(s));
        let end = "giochi-da-tavolo/config.txt";
        assert_eq!(path_from(os("/x"), os("/h")), Some(PathBuf::from("/x").join(end)));
        for xdg in [None, os(""), os("relativo")] {
            assert_eq!(path_from(xdg, os("/h")), Some(PathBuf::from("/h/.config").join(end)));
        }
        assert_eq!(path_from(None, None), None);
        assert_eq!(path_from(None, os("")), None);
    }

    #[test]
    fn righe_errate_ignorate() {
        let p = Prefs::parse("spazzatura\n theme = dark \nlang=xx\nlang=de\nlang=??\naltro=1\n=\n");
        assert_eq!(p, Prefs { dark: Some(true), lang: Some(Lang::De) });
        assert_eq!(Prefs::parse("theme=viola"), Prefs::default());
    }

    #[test]
    fn salva_rilegge_e_non_fallisce_male() {
        let dir = std::env::temp_dir().join(format!("prefs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("sotto").join("config.txt");
        assert_eq!(Prefs::load(&path), Prefs::default(), "file assente");
        for lang in Lang::ALL {
            let prefs = Prefs { dark: Some(false), lang: Some(lang) };
            prefs.save(&path).unwrap();
            assert_eq!(Prefs::load(&path), prefs);
        }
        std::fs::write(&path, [0xff, 0xfe, 0x00]).unwrap();
        assert_eq!(Prefs::load(&path), Prefs::default(), "file non UTF-8");
        // la "cartella" è un file: la scrittura fallisce con un errore, senza panico
        let blocked = path.join("config.txt");
        assert!(Prefs::default().save(&blocked).is_err());
        assert_eq!(Prefs::load(&dir), Prefs::default(), "è una cartella");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
