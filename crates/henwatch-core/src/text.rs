//! Limpeza do que vem de terceiros. O texto continua sendo de quem escreveu: só saem
//! os caracteres que enganam o olho ou quebram a tela.

/// Uma linha, sem controle nem inversão de direção, com no máximo `max` caracteres.
pub fn line(raw: &str, max: usize) -> String {
    let first = raw.lines().next().unwrap_or_default();
    cut(first.trim().chars().filter(|c| !hidden(*c)), max)
}

/// Várias linhas, com a mesma limpeza.
pub fn block(raw: &str, max: usize) -> String {
    let kept = raw.trim().chars().filter(|c| *c == '\n' || !hidden(*c));
    cut(kept, max)
}

fn cut(chars: impl Iterator<Item = char>, max: usize) -> String {
    let mut chars = chars;
    let mut out: String = chars.by_ref().take(max).collect();
    if chars.next().is_some() {
        out.push('…');
    }
    out
}

fn hidden(c: char) -> bool {
    c.is_control() || matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}')
}

#[cfg(not(target_arch = "wasm32"))]
/// Uma impressão digital por extenso.
pub(crate) fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::with_capacity(bytes.len() * 2), |mut out, byte| {
        _ = write!(out, "{byte:02x}");
        out
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tira_o_que_engana_o_olho() {
        assert_eq!(line("fix\u{202E}: abc\u{7}\nresto", 50), "fix: abc");
        assert_eq!(block("a\r\nb\u{200B}", 50), "a\nb");
    }

    #[test]
    fn corta_sem_quebrar_acento() {
        assert_eq!(line("ação longa", 4), "ação…");
        assert_eq!(line("ação", 4), "ação");
    }
}
