# Mudanças

O que mudou em cada versão, da mais nova para a mais antiga. A numeração segue o [versionamento semântico](https://semver.org/lang/pt-BR/): enquanto o app está em 0.x, o número do meio sobe com novidades e o último, só com correções.

## [Não publicado]

### Adicionado
- Versão para o navegador, no computador e no celular, sem instalar. Acompanha os mesmos projetos, aceita outros e filtra pelo firmware. Não avisa com a página fechada nem lê do PS5.

### Corrigido
- Versão publicada só como "RELEASE" mostra o começo das notas no lugar.

## [0.10.0] - 2026-12-30

O painel de cada projeto mostra o que mudou por último, mesmo quando não há novidade.

### Adicionado
- O painel mostra o título da última mudança e um histórico recente, mesmo quando o projeto está em dia. Clicar numa linha abre a mudança no GitHub.
- O painel diz o que é acompanhado em cada projeto: versões ou commits.
- O gráfico tem legenda, e o balão resume o dia quando houve mais de uma mudança.

### Alterado
- O que é novo aparece primeiro, separado do que você já viu. Cada mudança traz o tipo ao lado, no lugar da lista dividida por tipo.
- O projeto aberto tem uma borda colorida na lista, e `Verificar agora` virou o botão principal.
- `Marcar como visto` só aparece quando há novidade.
- `Remover projeto` foi para o menu `⋯`, ao lado do nome, e agora pede confirmação.

## [0.9.0] - 2026-12-29

O app volta a só avisar e ler: a cópia de saves saiu.

### Adicionado
- A versão do app, no rodapé. Clique nela para ver o que mudou em cada uma.

### Alterado
- Abrir o HENwatch com ele já aberto só mostra a janela.

### Removido
- `Guardar os saves neste computador`. O [ps5upload](https://github.com/phantomptr/ps5upload) faz isso melhor e também devolve o save ao console. As cópias que você já tem continuam em `~/.local/share/henwatch/saves`: o app não usa mais essa pasta e não apaga nada.

## [0.8.0] - 2026-12-29

O app pode guardar no computador os saves do seu PS5, em várias versões. Continua só lendo do console.

### Adicionado
- `Guardar os saves neste computador`, nas configurações. Copia o que mudou a cada 15 minutos, ao abrir o app e em `Verificar agora`, com o PS5 ligado e o FTP aberto.
- Ficam as 10 últimas cópias de cada jogo e a última de cada dia da semana. Um save estragado não apaga os bons, e o que você apagar no PS5 continua no computador.
- Se o jogo gravar durante a cópia, ela é descartada e o app tenta de novo.

Copiar ainda não é restaurar: o app não devolve o save ao console. O save é criptografado, então a cópia só deve servir no mesmo PS5 e no mesmo usuário. A volta foi testada à mão com um jogo de PS5, no firmware 14.42. Não testado com jogos de PS4, com o FTP do zftpd nem no Windows.

## [0.7.0] - 2026-12-29

O app pode ler do seu PS5 o firmware e as versões guardadas. Só lê, e só se você ligar.

### Adicionado
- `Ler do console`, nas configurações: acha o PS5 na rede, ou usa o IP que você digitar, e preenche o firmware sozinho.
- No painel do nexHEN e do kstuff-ng, a versão guardada no console. Se houver uma mais nova no GitHub, a linha fica em destaque.
- A versão é reconhecida pelo conteúdo do arquivo, comparado com os publicados no GitHub. Arquivo diferente aparece como `versão não reconhecida`.
- Com o console desligado, fica a última leitura, com a data.

Para ler as versões, o PS5 precisa estar desbloqueado e com o FTP aberto. O firmware ele informa só por estar ligado. Guardado não quer dizer rodando, e o ElNino não aparece porque é uma página da web. Testado num PS5 com firmware 14.42 e o FTP do nexHEN; ainda não testado com o do zftpd nem no Windows.

## [0.6.0] - 2026-12-29

### Adicionado
- Ícone do app, a letra H, na janela, no menu e na bandeja.
- Receita do pacote para Arch e CachyOS, com o HENwatch no menu de aplicativos.

### Corrigido
- As instruções de instalação não citavam o `qt6-svg`. Sem ele, o ícone da bandeja não aparece.

## [0.5.0] - 2026-12-29

Você escolhe o que acompanhar e diz qual é o firmware do seu console.

### Adicionado
- `Adicionar projeto`: cole `dono/projeto` ou o link do GitHub. O app descobre sozinho se acompanha versões ou commits.
- `Remover projeto`, também para os três que já vêm com o app. Se ele voltar para a lista, continua de onde você parou.
- Tela de configurações, na engrenagem, com o firmware do seu PS5 escolhido numa lista.
- `Avisar só do que afeta meu console`: esconde o firmware que não cobre a sua versão e diz quantas mudanças escondeu. Correções continuam aparecendo.

### Alterado
- Passar o mouse num traço da linha do tempo mostra também o tipo da mudança. A legenda fixa embaixo dela saiu.

Firmware novo entra na lista junto com uma versão nova do app. Testado no KDE Plasma; ainda não testado no Windows.

## [0.4.0] - 2026-12-29

O app passa a trabalhar de fundo: você fecha a janela e ele continua avisando.

### Adicionado
- Ícone na bandeja do sistema. Fechar a janela a esconde ali, e o app segue verificando.
- Notificação do sistema quando chega firmware ou correção, se a janela não estiver em foco.
- Menu do ícone: abrir, verificar agora e sair.
- O ícone ganha um ponto âmbar quando há algo que vale atualizar.

### Alterado
- Fechar a janela não fecha mais o app. Para sair, use "Sair" no menu do ícone.

No KDE, a bandeja e as notificações usam o StatusNotifierItem. Testado com uma bandeja no Linux; ainda não testado no Plasma de verdade nem no Windows.

## [0.3.0] - 2026-12-29

A janela passa a mostrar o que está no GitHub. Ela ainda precisa ficar aberta para verificar.

### Adicionado
- Verificação ao abrir e a cada hora. Se algo falhar, tenta de novo em 10 minutos.
- Histórico real de cada projeto na linha da maré, com as últimas 40 mudanças.
- `Marcar como visto` fica guardado e vale ao reabrir o app.
- Horário da última verificação no rodapé.
- Espera o tempo que o GitHub pedir quando o limite de consultas acaba.

### Alterado
- Os dados de exemplo agora só aparecem com `--exemplo`.

Ainda não testado no KDE Plasma nem no Windows.

## [0.2.0] - 2026-12-29

A janela, ainda com dados de exemplo. A verificação de verdade continua só no terminal.

### Adicionado
- Lista de projetos com o estado de cada um: `Em dia`, `Tem novidade`, `Vale atualizar`, `Verificando` e `Não deu certo`.
- Painel com as mudanças separadas por tipo e o link para conferir no GitHub.
- Linha da maré: cada traço é uma mudança, com firmware e correções acima. O tracejado mostra onde parou a sua última visita, e o título aparece ao passar o mouse.
- Tema claro e escuro, conforme o do sistema, com as fontes do sistema.
- Uso completo pelo teclado. `F5` verifica agora.

Testado no Linux com o Qt 6.4. Ainda não testado no KDE Plasma nem no Windows.

## [0.1.0] - 2026-12-29

Primeira versão, só com o núcleo e em código-fonte. Ainda não há janela, pacote nem instalador.

### Adicionado
- Acompanhamento do ElNino por commits, e do nexHEN e do kstuff-ng por versões publicadas.
- Separação das mudanças em firmware, correções, novidades, desempenho e documentação.
- Aviso de quais executáveis do PS5 mudaram junto com os commits.
- Registro do que já foi avisado e do que já foi visto, em separado: a novidade só sai da tela quando você marca como vista.
- Detecção de histórico reescrito pelo autor.
- `cargo run --example verificar`, para testar no terminal. Ainda não testado contra o GitHub de verdade.

[Não publicado]: https://github.com/fabiogomes95/henwatch-ps5/compare/v0.10.0...HEAD
[0.10.0]: https://github.com/fabiogomes95/henwatch-ps5/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/fabiogomes95/henwatch-ps5/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/fabiogomes95/henwatch-ps5/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/fabiogomes95/henwatch-ps5/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/fabiogomes95/henwatch-ps5/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/fabiogomes95/henwatch-ps5/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/fabiogomes95/henwatch-ps5/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/fabiogomes95/henwatch-ps5/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/fabiogomes95/henwatch-ps5/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/fabiogomes95/henwatch-ps5/releases/tag/v0.1.0
