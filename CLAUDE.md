# HENwatch PS5

App de mesa para Linux e Windows que avisa quando os projetos de homebrew do PS5 mudam no GitHub. Feito para o KDE, funciona em outros ambientes. Interface em português. Projeto não oficial, sem ligação com a Sony nem com os autores acompanhados.

- **Licença:** GPL-3.0-only, a mesma do KOrreio.
- **Nome público:** HENwatch PS5. **Na janela, no menu e na notificação:** HENwatch. **Repositório e pacote:** `henwatch-ps5`.

## Stack
- Rust, Qt 6 e QML pelo `cxx-qt`. Kirigami só onde ajuda no comportamento do KDE.
- `crates/henwatch-core/`: regras, rede e estado. Não importa Qt nem nada específico de um sistema.
- `crates/henwatch-app/`: janela, bandeja e notificação. Não tem regra de negócio.

## Onde fica cada coisa
```
crates/henwatch-core/     regras, testes e o exemplo de terminal
crates/henwatch-app/
  src/                    Rust da janela
  qml/telas/              janela e as partes dela
  qml/componentes/        peças que se repetem
  qml/tema/               cores, fontes e medidas
  dados/                  dados de exemplo
docs/                     DESIGN.md, DESIGN-BASE.md e imagens
pacotes/linux/            atalho do menu e ficha do app
pacotes/aur/              PKGBUILD que compila
pacotes/aur-bin/          PKGBUILD do programa pronto
```
- Na raiz, só o que o GitHub, o Cargo ou as ferramentas procuram lá. Arquivo novo na raiz: perguntar antes.
- Nome de arquivo e de tipo em inglês no código; pasta e documento em português.

## O que acompanha
| Projeto | Repositório | Como |
| --- | --- | --- |
| ElNino | `BreadJS/elnino` | Commits da `main`: em 29/12/2026 não publicava release nem tag |
| nexHEN | `ItsJokerZz/nexHEN` | Releases |
| kstuff-ng | `EchoStretch/kstuff-ng` | Releases |

## Regras
- Só lê e avisa. Nunca instala, envia, apaga ou inicia nada no console.
- Ler do console é opcional e vem desligado. O `ftp.rs` só tem comandos de leitura: não acrescentar outro. No Payload Manager, só `GET`.
- Versão no console: pelo SHA-256 do arquivo contra o `digest` dos Releases, nunca pelo nome. Só nexHEN e kstuff-ng (`console.rs`); o ElNino é página da web.
- A última leitura fica em `console.json`. Console desligado não apaga o que se sabia.
- Saves (`saves.rs`): copia para o computador, não grava no console. Baixa duas vezes e só guarda se as duas leituras e a lista da pasta forem iguais; o FTP mostra a hora sem segundos, então confere de novo na visita seguinte.
- As cópias ficam em `saves/`, com a lista em `saves.json`. O app só apaga cópia antiga que ele mesmo fez, e nunca porque o save sumiu do console.
- Save é dado pessoal: nada de save, código de usuário ou IP do console no repositório.
- Nunca dizer que o console está atualizado: guardado não é o mesmo que rodando.
- Comparar commits por SHA, nunca por data. Um PR antigo aceito hoje traz commits com data velha.
- Merge não conta como mudança. Release nova é a publicada depois da última vista, pela data: um rascunho antigo publicado hoje tem `id` menor. O `id` evita avisar duas vezes.
- Histórico reescrito (404 na comparação): avisar e adotar o commit atual como novo ponto de partida.
- Só gravar que avisou depois que o aviso saiu (`confirm_notified`). Gravação por troca atômica.
- `Visto` e `avisado` são coisas diferentes: notificar não tira a novidade da tela, só `Marcar como visto` tira.
- Primeira execução registra o ponto de partida, sem avisar.
- Falha em um projeto não impede os outros nem apaga o que já se sabia.
- Sem token, o GitHub aceita 60 consultas por hora. Verifica a cada 60 min, ou em 10 se algo falhou. Ao bater no limite, esperar o horário que o GitHub informar.
- Título, nota de versão e nome de arquivo vêm de terceiros: mostrar como texto puro, sem interpretar HTML. Abrir só link `https://github.com/`.
- Firmware informado à mão, numa lista (`firmware.rs`). Firmware novo do PS5 entra ali. O que o console informa vale mais que o escolhido à mão.
- O filtro do console só esconde firmware que cita outras versões. Na dúvida, mostra; e a tela diz quantas escondeu.
- Todo projeto pode ser removido. O ponto já visto fica guardado.
- Configurações em `ajustes.json`, separadas do que já foi visto (`estado.json`).
- Token, se existir, fica no KWallet ou no chaveiro do sistema (no Windows, o Gerenciador de Credenciais). Nunca em arquivo ou log.
- Sem `unwrap()`, `expect()` ou `panic!` fora de testes. Erro em português: o que houve e o que dá para fazer.
- Toda chamada de rede tem tempo limite e não trava a janela.

## QML
- Compatível com o Qt 6.4, o do Ubuntu 24.04. Nada de propriedade mais nova sem alternativa.
- Texto só pelo `PlainText`, que nunca interpreta HTML.
- Todo arquivo importa `io.github.fabiogomes95.henwatch`; sem isso o `Theme` não é achado.
- Nome de propriedade não começa com `on` seguido de maiúscula: o QML entende como sinal.
- A bandeja e a notificação vêm do `Qt.labs.platform` (no KDE, o StatusNotifierItem). Por isso o app usa `QApplication` (não `QGuiApplication`) e liga o módulo `Widgets`.
- Ícones do app e da bandeja em `qml/icones/`, registrados pelo `icones.qrc`, em `qrc:/henwatch/`.
- Fechar a janela não fecha o app: `onClosing` esconde e ele segue na bandeja. Sair é só pelo menu do ícone.
- A notificação só é confirmada (`notified`) depois de sair, para não repetir.

## Visual
- Seguir o `docs/DESIGN.md` e o `docs/DESIGN-BASE.md`. Leia os dois antes de mexer em QML.
- Cor só pelos tokens. Nenhum HEX nem nome de fonte fora do arquivo de tema.
- Cor, fonte ou medida nova: propor antes. Quem decide é o Fabio.

## Etapas
1. `henwatch-core` com testes. **Feita.**
2. Janela com a lista, o painel e a linha da maré, usando dados de exemplo. **Feita.**
3. Ligar os dois, com verificação periódica e o histórico de cada projeto. **Feita.**
4. Bandeja e notificação. **Feita.**
5. `Meu console` (firmware) e `Adicionar projeto`. **Feita.**
6. Ler do console o firmware e as versões guardadas. **Feita.**
7. Pacote para o AUR. **Feita.** A cada versão, depois do Release: copiar o `pacotes/aur/PKGBUILD`, gerar o `.SRCINFO` e enviar, com o ok do Fabio. Quando o `compilar.yml` anexar o pacote ao Release, trocar a versão e o SHA-256 no `pacotes/aur-bin/PKGBUILD` e enviar também o `henwatch-ps5-bin`.
   - Se o Qt do Arch mudar e o programa pronto não abrir, só uma versão nova resolve: o arquivo já anexado não se troca.
8. Guardar os saves do PS5 no computador, só copiando. **Feita.**
9. Devolver um save ao console, com confirmação. É a única gravação permitida, e só quando o Fabio aprovar o desenho.
10. Windows: instalador, bandeja e notificação de lá.

Android fica fora por enquanto. Se voltar, o caminho é uma tela em Kotlin sobre o mesmo núcleo.

Uma etapa por vez. Não adiantar a próxima sem o ok do Fabio.

## Verificação
- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- Os testes não acessam a internet: usam respostas prontas em `tests/respostas/`.
- Contra o GitHub de verdade: `cargo run -p henwatch-core --example verificar`.
- O `ao-vivo.yml` roda essa mesma verificação no servidor do GitHub a cada mudança no núcleo. Se falhar sozinho, pode ser o GitHub fora do ar.
- Sem internet, na compilação de teste, `HENWATCH_API=http://127.0.0.1:PORTA` aponta a janela para um servidor local.
- Mudou o visual: abrir com `cargo run -p henwatch-app -- --exemplo NOME` em `vazio`, `falha`, `longo`, `dia`, `ajustes`, `adicionar` e `console`, no claro e no escuro, só com o teclado e na janela mínima. O terminal não pode mostrar aviso do QML.

## Versões
- Cada etapa pronta vira uma versão. O número muda em três lugares: `Cargo.toml` da raiz (o `Cargo.lock` acompanha), `pacotes/aur/PKGBUILD` e `pacotes/linux/*.metainfo.xml`. O `lancar.yml` confere.
- Mudança que quem usa percebe entra no `CHANGELOG.md`, em `Não publicado`, no mesmo commit.
- Para lançar: passar `Não publicado` para a versão com a data, atualizar os links do rodapé, commit `chore: versão X.Y.Z` e tag `vX.Y.Z`. O `lancar.yml` publica o Release com o texto do `CHANGELOG.md`.
- O `CHANGELOG.md` diz também o que ainda não foi testado.

## Git
- Autor é só o Fabio. Nada de `Co-Authored-By`, "Generated with" ou menção a IA em commit, PR, código ou README.
- Mensagem em português, curta, um assunto por commit.
- Nunca dar push sem o Fabio pedir.
- Conferir a lista de arquivos antes de cada commit. Nada de `git add -A` às cegas.
- Nada de token, caminho pessoal ou arquivo de estado no repositório.
