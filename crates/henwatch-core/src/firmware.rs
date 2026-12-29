//! O firmware do console e o que o texto de uma mudança diz sobre ele.
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

/// As versões do PS5 que os projetos de homebrew conhecem, da mais antiga à mais nova. Conferida
/// em 29/12/2026 nas tabelas do ps5-payload-dev/sdk e do kstuff-ng. Firmware novo entra no fim.
#[rustfmt::skip]
const KNOWN: [(u8, u8); 74] = [
    (1, 0), (1, 1), (1, 2), (1, 5), (1, 10), (1, 11), (1, 12), (1, 13), (1, 14),
    (2, 0), (2, 20), (2, 25), (2, 26), (2, 30), (2, 50), (2, 70),
    (3, 0), (3, 10), (3, 20), (3, 21),
    (4, 0), (4, 2), (4, 3), (4, 50), (4, 51),
    (5, 0), (5, 2), (5, 10), (5, 50),
    (6, 0), (6, 2), (6, 50),
    (7, 0), (7, 1), (7, 20), (7, 40), (7, 60), (7, 61),
    (8, 0), (8, 20), (8, 40), (8, 60),
    (9, 0), (9, 5), (9, 20), (9, 40), (9, 60),
    (10, 0), (10, 1), (10, 20), (10, 40), (10, 60),
    (11, 0), (11, 20), (11, 40), (11, 60),
    (12, 0), (12, 2), (12, 20), (12, 40), (12, 60), (12, 70),
    (13, 0), (13, 20), (13, 40), (13, 42), (13, 60),
    (14, 0), (14, 10), (14, 20), (14, 22), (14, 23), (14, 40), (14, 42),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Firmware {
    major: u8,
    minor: u8,
}

impl Firmware {
    /// Da mais nova à mais antiga, como na lista da tela.
    pub fn known() -> impl Iterator<Item = Self> {
        KNOWN.iter().rev().map(|&(major, minor)| Self { major, minor })
    }

    /// Se uma linha sobre firmware serve para este. Na dúvida, serve: esconder o que
    /// interessa é pior que mostrar o que não interessa.
    pub(crate) fn covered_by(self, line: &str) -> bool {
        let lower = line.to_lowercase();
        let words = words(&lower);
        // "13.60 and below": não vale a pena adivinhar para que lado vai.
        let open = ["all", "any", "below", "lower", "older", "earlier", "above", "higher", "newer", "later", "up", "until"];
        if words.iter().any(|w| open.contains(&w.text)) || lower.contains('+') || lower.contains(['<', '>', '≤', '≥']) {
            return true;
        }
        let mut doubt = true;
        let mut last: Option<(Self, usize)> = None;
        for word in words {
            let Some((low, high)) = span(word.text) else { continue };
            let end = word.start + word.text.len();
            // "14.00-14.42" e "14.00 to 14.42".
            let from = last
                .filter(|(_, stop)| matches!(lower[*stop..word.start].trim(), "-" | "–" | "—" | "~" | "to" | "through" | "thru"))
                .map_or(low, |(first, _)| first);
            if from <= self && self <= high {
                return true;
            }
            // Abaixo de 3.00 se confunde com a versão do próprio programa: não basta para esconder.
            doubt &= high.major < 3;
            last = Some((low, end));
        }
        doubt
    }
}

struct Word<'a> {
    text: &'a str,
    start: usize,
}

fn words(line: &str) -> Vec<Word<'_>> {
    let mut start = 0;
    line.split_inclusive(|c: char| !(c.is_alphanumeric() || c == '.'))
        .filter_map(|piece| {
            let at = start;
            start += piece.len();
            let piece = piece.trim_end_matches(|c: char| !c.is_alphanumeric());
            let text = piece.trim_start_matches('.');
            (!text.is_empty()).then_some(Word { text, start: at + piece.len() - text.len() })
        })
        .collect()
}

/// `14.42` é uma versão só; `14.xx`, todas as 14. Com "v" na frente é versão de programa.
fn span(word: &str) -> Option<(Firmware, Firmware)> {
    let (major, minor) = word.split_once('.')?;
    if matches!(minor, "x" | "xx") {
        let major = number(major)?;
        return Some((Firmware { major, minor: 0 }, Firmware { major, minor: 99 }));
    }
    let one: Firmware = word.parse().ok()?;
    // As antigas são uma lista fechada; das novas ainda podem sair outras.
    (one.major >= 10 || KNOWN.contains(&(one.major, one.minor))).then_some((one, one))
}

fn number(raw: &str) -> Option<u8> {
    ((1..=2).contains(&raw.len()) && raw.bytes().all(|b| b.is_ascii_digit())).then(|| raw.parse().ok())?
}

impl FromStr for Firmware {
    type Err = Error;
    fn from_str(raw: &str) -> Result<Self> {
        let parts = raw.split_once('.').filter(|(_, minor)| minor.len() == 2);
        let parts = parts.and_then(|(major, minor)| Some((number(major)?, number(minor)?)));
        parts.map(|(major, minor)| Self { major, minor }).ok_or(Error::BadFirmware)
    }
}

impl TryFrom<String> for Firmware {
    type Error = Error;
    fn try_from(raw: String) -> Result<Self> {
        raw.parse()
    }
}

impl From<Firmware> for String {
    fn from(firmware: Firmware) -> Self {
        firmware.to_string()
    }
}

impl fmt::Display for Firmware {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{:02}", self.major, self.minor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lista_esta_em_ordem_e_sem_repetir() {
        assert!(KNOWN.is_sorted_by(|a, b| a < b));
        assert_eq!(Firmware::known().next().unwrap().to_string(), "14.42");
        assert!(Firmware::known().all(|f| f.to_string().parse::<Firmware>().unwrap() == f));
    }

    #[test]
    fn recusa_o_que_nao_e_firmware() {
        for raw in ["", "14", "14.4", "14.420", "x.42", "114.42", "14.4x", "+1.00"] {
            assert!(raw.parse::<Firmware>().is_err(), "{raw}");
        }
    }

    #[test]
    fn sabe_quem_a_linha_cobre() {
        for (mine, line, covered) in [
            ("14.42", "firmware: Update offsets for PS5 firmware version 14.42", true),
            ("14.23", "firmware: Update offsets for PS5 firmware version 14.42", false),
            ("14.23", "**Supports Firmware 1.00-14.42**", true),
            ("14.42", "**Supports Firmware 1.00-13.60**", false),
            ("14.20", "adds full support for firmware 14.00 to 14.42, 120Hz", true),
            ("9.00", "adds full support for firmware 14.00 to 14.42, 120Hz", false),
            ("14.10", "| **14.00, 14.10, 14.20** | `kstuff-14xx.elf` |", true),
            ("14.22", "offsets for 14.00, 14.10, 14.20", false),
            ("14.42", "Firmware 14.xx", true),
            ("13.60", "Firmware 14.xx", false),
            ("9.00", "Add 9.60 offsets.", false),
            ("9.00", "- 9.00: offsets", true),
            // Na dúvida, mostra.
            ("9.00", "| **13.60 and below** | `kstuff.elf` |", true),
            ("9.00", "firmware 8.00+", true),
            ("9.00", "Update offsets", true),
            ("9.00", "1.05: update offsets", true),
            ("9.00", "v3.00: update offsets", true),
            ("9.00", "firmware server at 45.56.67.85", true),
        ] {
            assert_eq!(mine.parse::<Firmware>().unwrap().covered_by(line), covered, "{mine}: {line}");
        }
    }
}
