# HENwatch PS5

Avisa quando os projetos de homebrew do PS5 mudam no GitHub: ElNino, nexHEN, kstuff-ng e os que você adicionar. Mostra o que chegou desde a sua última visita e separa firmware e correções do resto.

**[Abrir no navegador](https://fabiogomes95.github.io/henwatch-ps5/)** · [Instalar no Linux](#instalar) · [English](#english)

> O HENwatch não desbloqueia o PS5: só acompanha os projetos e mostra o que mudou. Testado no KDE Plasma. No Windows, use pelo navegador: ainda não há instalador.

![Janela do HENwatch no tema claro](docs/img/claro.png)

![Janela do HENwatch no tema escuro](docs/img/escuro.png)

## Instalar

No Arch e no CachyOS, pelo [AUR](https://aur.archlinux.org/packages/henwatch-ps5-bin):

```bash
paru -S henwatch-ps5-bin
```

Esse já vem compilado. Se preferir compilar no seu computador, o que leva alguns minutos, use o [`henwatch-ps5`](https://aur.archlinux.org/packages/henwatch-ps5). Depois, abra o HENwatch pelo menu de aplicativos. Em outros sistemas, veja [como compilar](#compilar-e-abrir).

## Pelo navegador

Para só acompanhar, sem instalar: **https://fabiogomes95.github.io/henwatch-ps5/**, no computador ou no celular.

- Mostra os mesmos projetos, aceita outros e filtra pelo seu firmware.
- O que você marca fica guardado só naquele navegador.
- Não avisa com a página fechada nem lê do PS5. Para isso, instale o app.

## O que ele faz

- **Verifica de hora em hora** e avisa por notificação. Fechar a janela não fecha o app: ele continua na bandeja, e `Sair` fica no menu do ícone.
- **Separa o que importa:** firmware e correções aparecem em destaque. Se você informar o firmware do seu PS5, dá para avisar só do que afeta ele.
- **Mostra o histórico:** a última mudança, as mais recentes e um gráfico, com link para cada uma no GitHub. `Marcar como visto` separa o que é novo do que você já viu.
- **Acompanha outros projetos:** em `Adicionar projeto`, cole `dono/projeto` ou o link do GitHub.
- **Lê do PS5, se você quiser:** mostra o firmware e a versão guardada do nexHEN e do kstuff-ng.

Na primeira vez, o app só registra o ponto de partida: as novidades aparecem a partir daí.

## Ler do console

![Configurações com a leitura do console ligada, com dados de exemplo](docs/img/console.png)

Vem desligado. Para usar, abra a engrenagem e ligue `Ler do console`. O app procura o PS5 na rede de casa, ou usa o IP que você digitar.

- **Para o firmware,** basta o PS5 estar ligado.
- **Para as versões,** ele precisa estar desbloqueado e com o FTP aberto, na porta 2121 ou 2120.
- **Só lê.** Não instala, não envia e não muda nada no console.
- **Guardado não quer dizer rodando:** o app vê o arquivo, não o que está em uso.
- O ElNino não aparece porque é uma página da web, não um arquivo no console.

Testado num PS5 com firmware 14.42 e o FTP do nexHEN.

## Onde ficam os dados

Em `~/.local/share/henwatch/`: o que você já viu (`estado.json`), as suas escolhas (`ajustes.json`) e a última leitura do PS5 (`console.json`). O app só fala com o GitHub e, se você ligar, com o seu console.

## Compilar e abrir

No Arch e no CachyOS:

```bash
sudo pacman -S --needed base-devel rust qt6-base qt6-declarative qt6-svg
cargo run -p henwatch-app
```

No Ubuntu 24.04 ou mais novo, instale o Rust 1.89 ou mais novo pelo [rustup](https://rustup.rs) e:

```bash
sudo apt install build-essential libgl-dev qt6-base-dev qt6-declarative-dev qt6-declarative-dev-tools qml6-module-qtquick qml6-module-qtquick-window qml6-module-qtquick-layouts qml6-module-qtquick-templates qml6-module-qtqml-workerscript qml6-module-qt-labs-platform libqt6svg6
cargo run -p henwatch-app
```

Para ver as telas com dados de exemplo, acrescente `-- --exemplo` com `normal`, `vazio`, `falha`, `longo`, `dia`, `ajustes`, `adicionar`, `console` ou `mudancas`.

## Montar o site

O site roda as mesmas regras do app, compiladas para WebAssembly. Não precisa do Qt.

```bash
rustup target add wasm32-unknown-unknown
site/montar.sh
python3 -m http.server -d target/site 8000
```

Depois, abra `http://localhost:8000`.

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

PS5 homebrew update notifier for Linux, also available [in the browser](https://fabiogomes95.github.io/henwatch-ps5/). It does not jailbreak the console. It tracks El Nino (ElNino), nexHEN and kstuff-ng on GitHub and tells you what changed since your last visit. The app runs in the system tray, checks hourly and notifies on updates. Optionally, it reads the firmware and the stored nexHEN and kstuff-ng versions from your PS5 over the local network, read-only. The interface is in Portuguese. On Arch, install `henwatch-ps5-bin` (prebuilt) or `henwatch-ps5` from the AUR; there is no Windows installer yet.

## Aviso

Projeto não oficial, sem ligação com a Sony nem com os autores dos projetos acompanhados. PS5 é marca da Sony Interactive Entertainment.

## Versões

O histórico está no [CHANGELOG](CHANGELOG.md) e nos [Releases](https://github.com/fabiogomes95/henwatch-ps5/releases).

## Licença

[GPL-3.0-only](LICENSE)
