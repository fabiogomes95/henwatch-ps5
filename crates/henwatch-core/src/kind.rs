//! O tipo de uma mudança, deduzido do texto do autor. É palpite: a interface sempre
//! mostra o link para conferir.
use serde::{Deserialize, Serialize};

/// Em ordem de importância para quem usa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Kind {
    Firmware,
    Fix,
    Feature,
    Performance,
    Other,
    Docs,
}

impl Kind {
    /// Lê o título de um commit.
    pub fn of_title(title: &str) -> Self {
        Self::read(title, true)
    }

    /// O tipo sem contar o firmware: "fixed crash on 14.42" também é uma correção.
    pub(crate) fn besides_firmware(line: &str) -> Self {
        Self::read(line, false)
    }

    fn read(title: &str, firmware: bool) -> Self {
        let lower = title.to_lowercase();
        let words: Vec<&str> = lower.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
        let has = |list: &[&str]| words.iter().any(|w| list.contains(w));
        let starts = |list: &[&str]| words.iter().any(|w| list.iter().any(|p| w.starts_with(p)));

        // Documentação vem antes: "docs: add 14.42 to the table" não muda o programa.
        if words.first().is_some_and(|w| matches!(*w, "doc" | "docs" | "readme")) || has(&["readme", "license", "credits"]) {
            Self::Docs
        } else if firmware && (has(&["firmware", "firmwares", "offset", "offsets"]) || names_firmware(&lower)) {
            Self::Firmware
        } else if has(&["bug", "bugs", "retry", "oom", "prevent", "prevents"]) || starts(&["fix", "stabil", "harden", "crash"]) {
            Self::Fix
        } else if has(&["perf", "faster", "speed", "batch"]) || starts(&["optimi"]) {
            Self::Performance
        } else if has(&["feat", "add", "adds", "added", "new", "support", "supports", "autoload"]) || lower.contains("auto-load") {
            Self::Feature
        } else {
            Self::Other
        }
    }

    /// Lê o título e as notas de uma versão: vale a linha mais importante.
    pub fn of_release(title: &str, notes: &str) -> Self {
        std::iter::once(title).chain(notes.lines()).map(Self::of_title).filter(|k| *k != Self::Docs).min().unwrap_or(Self::Other)
    }
}

/// Procura um número de firmware, como 14.42. Só a partir de 10.00, porque abaixo disso
/// se confunde com versão de programa, e nunca depois de um "v".
fn names_firmware(lower: &str) -> bool {
    lower.split(|c: char| !(c.is_alphanumeric() || c == '.')).map(|w| w.trim_matches('.')).filter_map(|w| w.split_once('.')).any(
        |(major, minor)| {
            major.len() == 2 && minor.len() == 2 && minor.bytes().all(|b| b.is_ascii_digit()) && major.parse::<u8>().is_ok_and(|n| n >= 10)
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titulos_reais_do_elnino() {
        for (title, kind) in [
            ("firmware: Update offsets for PS5 firmware version 14.42", Kind::Firmware),
            ("Maybe 14.42 also works?", Kind::Firmware),
            ("14.40: Add firmware offsets and native chain support", Kind::Firmware),
            ("Stability: harden fd-table reclaim and reduce WebContent memory pressure", Kind::Fix),
            ("native: retry fd-table reclaim in-run on P12FD_ENTRY_MISS", Kind::Fix),
            ("perf(native): batch beacon telemetry instead of flushing every step", Kind::Performance),
            ("Auto-load Payload Manager over elfldr after jailbreak", Kind::Feature),
            ("Add pldmgr_v0.6.6 ELF payload", Kind::Feature),
            ("docs: add 14.42 and 14.40 to README firmware summary", Kind::Docs),
            ("Add GPLv3 LICENSE", Kind::Docs),
            ("Show a success banner when the jailbreak completes", Kind::Other),
        ] {
            assert_eq!(Kind::of_title(title), kind, "{title}");
        }
    }

    #[test]
    fn versao_de_programa_nao_e_firmware() {
        assert_eq!(Kind::of_title("bump to v14.42"), Kind::Other);
        assert_eq!(Kind::of_title("release 1.06"), Kind::Other);
        assert_eq!(Kind::of_title("prefixo sem conserto"), Kind::Other);
    }

    #[test]
    fn na_versao_vale_a_linha_mais_importante() {
        assert_eq!(Kind::of_release("v1.50", "- new menu\n- fixed crash\n- readme"), Kind::Fix);
        assert_eq!(Kind::of_release("v1.50", "Support for 14.42"), Kind::Firmware);
        assert_eq!(Kind::of_release("v1.50", ""), Kind::Other);
    }
}
