# Design do HENwatch PS5

Segue o [`DESIGN-BASE.md`](DESIGN-BASE.md). Aqui fica só o que é deste app.

A tela responde a uma pergunta: **mudou algo que vale a pena atualizar?**

## Cores

Neutras, com um acento só: azul-aço, dessaturado. Ele aparece em dois lugares, a borda do projeto aberto e o botão `Verificar agora`. Fora isso, a única cor visível é a dos estados.

| Token | Escuro | Claro | Uso |
| --- | --- | --- | --- |
| `bg` | `#121312` | `#E6E8E5` | Painel e linha selecionada |
| `surface` | `#1B1C1B` | `#F6F7F5` | Lista, barra superior, barra de status |
| `raised` | `#262826` | `#FFFFFF` | Botão secundário |
| `line` | `#313331` | `#CDD0CB` | Divisória |
| `line_strong` | `#757873` | `#70746E` | Borda de controle, traço já visto |
| `text` | `#E9EAE6` | `#1B1D1A` | Conteúdo |
| `text_muted` | `#A7AAA4` | `#515550` | Metadado |
| `accent` | `#8FA8BD` | `#3F5B73` | Borda esquerda do projeto aberto e `Verificar agora`, mais nada |
| `strong` | `#E6E6DF` | `#262825` | Foco, caixa marcada, traço novo |
| `on_accent` | `#181917` | `#F6F7F5` | Texto sobre `accent` e `strong` |
| `ok` | `#93C9A1` | `#2C6E40` | Ícone de `Em dia` |
| `warning` | `#EEB366` | `#875000` | `Vale atualizar` |
| `danger` | `#F2948A` | `#A8321F` | `Não deu certo` |

Pior caso nas três superfícies: texto 12,3:1, texto apagado 6,2:1, estados 5,0:1, `line_strong` 3,3:1 e `accent` 5,7:1. Texto sobre o acento: 6,6:1.

**Diferença do design base:** ele não usa barra colorida na lateral. Aqui a linha aberta tem uma de 3 px, porque só o fundo não deixava claro qual projeto estava no painel. Vale só para essa linha.

## Linha da maré

O componente próprio. Mostra os commits de um projeto na ordem em que chegaram.

- Cada traço é um commit. Merge não conta.
- Acima da linha: firmware e correções. Abaixo: o resto. Documentação tem meia altura.
- O tracejado vertical marca a última visita. O que veio depois fica em `strong`, com 4 px; o que já foi visto, em `line_strong`, com 2 px.
- Mostra os últimos 40. Embaixo, a data do primeiro e a quantidade de novos.
- Legenda de uma linha embaixo: `Traço para cima: firmware ou correção. Para baixo: outras mudanças.` Na tela, nunca "maré".
- Passar o mouse mostra o título, o tipo e a data. Se o dia teve mais de uma mudança, também o resumo dele: `Nesse dia: 5 mudanças, 2 de firmware ou correção`. No teclado, `Tab` chega à linha e as setas andam pelos traços.
- Leitor de tela recebe a frase: `40 mudanças desde 22 de dezembro; 7 novas`.
- Projeto que publica versões usa a mesma linha, com um traço por versão.

## Estados de um projeto

| Estado | Ícone | Cor | Quando |
| --- | --- | --- | --- |
| `Em dia` | ✓ | ícone `ok`, texto apagado | Nada novo desde a última visita |
| `Tem novidade` | ponto | texto | Mudou, mas sem firmware nem correção |
| `Vale atualizar` | ⚠ | `warning` | Chegou correção ou suporte a firmware |
| `Verificando` | girando | texto | Consulta em andamento |
| `Não deu certo` | ✕ | `danger` | O GitHub não respondeu ou recusou; motivo no painel |

- O tipo vem do título do commit, por palavras-chave. É um palpite, e o link para o GitHub fica sempre à vista.
- Falha não apaga o que já se sabia: a lista antiga continua, com a hora da última verificação que funcionou.
- Sem o firmware do console informado, o filtro `Avisar só do que afeta meu console` fica desativado e a linha diz `Informe o firmware para usar`.

## Tela

- Lista de 236 px à esquerda, painel à direita.
- Janela: 960 × 640; mínimo 720 × 480.
- Topo: nome, quantidade de novidades, `Marcar como visto` (secundário, só aparece com novidade), engrenagem e `Verificar agora` (principal).
- Painel, nesta ordem: nome e menu `⋯`; versão, data e modo (`releases` ou `commits · ramo principal`); título da última mudança; linha da maré; histórico e link.
- **Histórico:** uma linha por mudança, com commit ou versão, título, tipo e data. Clicar abre no GitHub. O que é novo fica em cima, em `text`, sob `Novo desde a última visita`; depois da divisória, as 8 últimas já vistas, em `text_muted`. Não faz consulta a mais.
- Rodapé: hora da última verificação à esquerda e a versão do app à direita. A versão abre as mudanças de cada uma.
- `F5` verifica agora.
- Fechar a janela a esconde na bandeja; o app continua verificando. Sair é pelo menu do ícone.
- Notificação do sistema quando chega novidade, se a janela não estiver em foco. Título "HENwatch", corpo como "ElNino: 2 novidades".
- Ícone do app: a letra H, em `strong` sobre `surface`, do tema escuro.
- Ícone da bandeja: o mesmo H, sem fundo. Com algo a atualizar, ganha um ponto âmbar no canto.
- **Configurações:** a engrenagem do topo troca o painel; a lista continua à vista, sem linha aberta. Clicar num projeto, na engrenagem ou `Esc` volta.
- **Ler do console:** nas configurações, desligado de início. Ligado, mostra o IP, `Procurar na rede` e a hora da leitura. O firmware lido trava a lista manual.
- **No painel:** `No seu console: v1.05`, abaixo da versão. Em `warning`, com ícone, se o GitHub tem uma mais nova.
- **Adicionar projeto:** no pé da lista. Vira um campo com `Adicionar` e `Cancelar`; o erro aparece embaixo do campo.
- **Remover projeto:** no menu `⋯`, em `danger` só com o mouse ou o foco. Pede confirmação no próprio painel, com o foco em `Cancelar`.
- Mudança escondida pelo filtro do console é contada no painel: a tela não diz que não chegou nada.
- **Vazia:** `Nenhum projeto acompanhado.` e `Adicionar projeto`.

## Texto

- O título do commit aparece como o autor escreveu, em inglês. Tradução, se entrar, vem marcada como tradução.
- Notificação: `ElNino: 2 correções novas`. Várias de uma vez viram uma só.
- O app só avisa. Nunca diz que o console está atualizado: ele vê o arquivo guardado, não o que está rodando.

## Site

- Mesmas cores, textos e ordem do painel. Muda só o que o navegador pede.
- Abaixo de 720 px, a lista fica em cima do painel e a página inteira rola. Botão e campo têm 40 px, e no histórico o título vai para a linha de baixo.
- Sem versão no rodapé: no lugar, `Instalar o app`.
- O filtro se chama `Mostrar só o que afeta meu console`, porque o site não avisa.
