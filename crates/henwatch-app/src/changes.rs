//! As mudanças de cada versão, tiradas do CHANGELOG.md que vai dentro do programa.
use serde::Serialize;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const CHANGELOG: &str = include_str!("../../../CHANGELOG.md");

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Version {
    pub version: String,
    /// `2026-12-29`.
    pub date: String,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Shape {
    Heading,
    Item,
    Text,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Block {
    pub shape: Shape,
    pub text: String,
}

/// Da versão mais nova à mais antiga.
pub fn versions() -> Vec<Version> {
    parse(CHANGELOG)
}

fn parse(raw: &str) -> Vec<Version> {
    let mut all: Vec<Version> = vec![];
    // `Não publicado` não tem data, e o que está nele ainda não é uma versão.
    let mut open = false;
    for line in raw.lines().map(str::trim) {
        if let Some(title) = line.strip_prefix("## ") {
            let parts = title.strip_prefix('[').and_then(|t| t.split_once("] - "));
            open = parts.is_some();
            all.extend(parts.map(|(version, date)| Version { version: version.into(), date: date.into(), blocks: vec![] }));
            continue;
        }
        // Os links do rodapé: `[0.1.0]: https://...`.
        let footer = line.starts_with('[') && line.contains("]: ");
        let Some(version) = all.last_mut().filter(|_| open && !line.is_empty() && !footer) else { continue };
        let (shape, text) = match (line.strip_prefix("### "), line.strip_prefix("- ")) {
            (Some(text), _) => (Shape::Heading, text),
            (_, Some(text)) => (Shape::Item, text),
            _ => (Shape::Text, line),
        };
        version.blocks.push(Block { shape, text: plain(text) });
    }
    all
}

/// Sem as marcas do Markdown: do link fica só o nome.
fn plain(text: &str) -> String {
    let (mut out, mut rest) = (String::new(), text);
    while let Some((before, after)) = rest.split_once('[') {
        let link = after.split_once("](").and_then(|(name, tail)| Some((name, tail.split_once(')')?.1)));
        let Some((name, tail)) = link else { break };
        out.push_str(before);
        out.push_str(name);
        rest = tail;
    }
    out.push_str(rest);
    out.replace('`', "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separa_as_versoes() {
        let raw = "# Mudanças\n\nIntrodução.\n\n## [Não publicado]\n\n- Ainda não.\n\n## [0.2.0] - 2026-12-29\n\nResumo.\n\n### Adicionado\n- Um `botão`.\n\n## [0.1.0] - 2026-12-28\n\n[0.2.0]: https://x\n";
        let all = parse(raw);
        assert_eq!(all.iter().map(|v| v.version.as_str()).collect::<Vec<_>>(), ["0.2.0", "0.1.0"]);
        let shapes: Vec<(Shape, &str)> = all[0].blocks.iter().map(|b| (b.shape, b.text.as_str())).collect();
        assert_eq!(shapes, [(Shape::Text, "Resumo."), (Shape::Heading, "Adicionado"), (Shape::Item, "Um botão.")]);
        assert!(all[1].blocks.is_empty());
    }

    #[test]
    fn link_vira_so_o_nome() {
        assert_eq!(plain("O [app](https://x) e o `outro` [aqui](https://y)."), "O app e o outro aqui.");
        assert_eq!(plain("Sem [link] nem (nada)"), "Sem [link] nem (nada)");
    }

    #[test]
    fn a_versao_do_programa_esta_na_lista() {
        let all = versions();
        assert_eq!(all[0].version, VERSION);
        assert!(all.iter().all(|v| !v.blocks.is_empty() && v.date.len() == 10));
    }
}
