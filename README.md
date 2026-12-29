# HENwatch PS5

Avisa quando os projetos de homebrew do PS5 mudam no GitHub: ElNino, nexHEN, kstuff-ng e os que você adicionar. Mostra o que chegou desde a sua última visita e separa firmware e correções do resto.

> **Em construção.** Já fica na bandeja verificando de fundo e avisa por notificação. Testado no KDE Plasma. Falta o instalador do Windows.

![Janela do HENwatch no tema claro](docs/img/claro.png)

![Janela do HENwatch no tema escuro](docs/img/escuro.png)

O app lê páginas públicas do GitHub e avisa. Se você ligar `Ler do console`, também lê do PS5, pela rede de casa, o firmware e as versões guardadas do nexHEN e do kstuff-ng. Não instala, não envia e não muda nada nele.

## Compilar e abrir

No Arch e no CachyOS:

```bash
sudo pacman -S --needed base-devel rust qt6-base qt6-declarative qt6-svg
cargo run -p henwatch-app
```

No Ubuntu 24.04 ou mais novo, instale o Rust 1.88 ou mais novo pelo [rustup](https://rustup.rs) e:

```bash
sudo apt install build-essential libgl-dev qt6-base-dev qt6-declarative-dev qt6-declarative-dev-tools qml6-module-qtquick qml6-module-qtquick-window qml6-module-qtquick-layouts qml6-module-qtquick-templates qml6-module-qtqml-workerscript qml6-module-qt-labs-platform libqt6svg6
cargo run -p henwatch-app
```

Na primeira vez, o app só registra o ponto de partida: as novidades aparecem a partir daí. O que você já viu fica em `~/.local/share/henwatch/estado.json`, e as suas escolhas, em `ajustes.json`, na mesma pasta.

Para ver as telas com dados de exemplo, acrescente `-- --exemplo` com `normal`, `vazio`, `falha`, `longo`, `dia`, `ajustes`, `adicionar` ou `console`.

## Testar o núcleo no terminal

Não precisa do Qt.

```bash
cargo run -p henwatch-core --example verificar
```

A primeira vez só registra o ponto de partida. Para ver um exemplo com mudanças:

```bash
cargo run -p henwatch-core --example verificar -- --desde 34bfec132ba5f9b212c2be34befdbd00964e2428
```

## English

PS5 homebrew update notifier for Linux and Windows. It tracks El Nino (ElNino), nexHEN and kstuff-ng on GitHub and tells you what changed since your last visit. Work in progress: it runs in the system tray, checks hourly in the background and notifies on updates; a Windows installer comes next.

## Aviso

Projeto não oficial, sem ligação com a Sony nem com os autores dos projetos acompanhados. PS5 é marca da Sony Interactive Entertainment.

## Versões

O histórico está no [CHANGELOG](CHANGELOG.md) e nos [Releases](https://github.com/fabiogomes95/henwatch-ps5/releases).

## Licença

[GPL-3.0-only](LICENSE)
