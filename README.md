# HENwatch PS5

Avisa quando os projetos de homebrew do PS5 mudam no GitHub: ElNino, nexHEN e kstuff-ng. Mostra o que chegou desde a sua última visita e separa firmware e correções do resto.

> **Em construção.** Por enquanto existe só o núcleo, sem janela.

O app só lê páginas públicas do GitHub e avisa. Não baixa, não instala e não envia nada ao console.

## Testar o núcleo

Precisa do Rust 1.88 ou mais novo.

```bash
cargo run --example verificar
```

A primeira vez só registra o ponto de partida. Para ver um exemplo com mudanças:

```bash
cargo run --example verificar -- --desde 34bfec132ba5f9b212c2be34befdbd00964e2428
```

## English

PS5 homebrew update notifier for Linux and Windows. It tracks El Nino (ElNino), nexHEN and kstuff-ng on GitHub and tells you what changed since your last visit. Work in progress: only the core exists so far.

## Aviso

Projeto não oficial, sem ligação com a Sony nem com os autores dos projetos acompanhados. PS5 é marca da Sony Interactive Entertainment.

## Versões

O histórico está no [CHANGELOG](CHANGELOG.md) e nos [Releases](https://github.com/fabiogomes95/henwatch-ps5/releases).

## Licença

[GPL-3.0-only](LICENSE)
