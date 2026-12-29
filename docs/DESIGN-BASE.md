# Design base

Vale para os apps de mesa: HENwatch PS5, KOrreio, io.legenda e Luma Control. Cada projeto tem um `DESIGN.md` curto, só com o que é dele: cores, componente próprio, estados e telas. Se os dois divergirem, vale o do projeto, com o motivo escrito.

## Direção

Ferramenta de mesa: densa, silenciosa e direta. O comum fica discreto. Cor só onde alguém precisa agir.

**Do KDE vem o comportamento:**
- tema claro ou escuro, fonte geral e fonte de largura fixa;
- notificação, bandeja e seletor de arquivos;
- atalhos e navegação por teclado.

**É nosso o visual:** cores, densidade, estados, textos e componentes. Não copia o Breeze.

O app funciona sem bandeja, porque nem todo ambiente tem uma.

## Cor

| Papel | Proporção | Uso |
| --- | --- | --- |
| `bg` | cerca de 60% | A maior área da tela |
| `surface` | cerca de 30% | A área de apoio e as barras |
| `raised` | dentro dos 30% | Botão secundário, menu |
| `accent` | até 10% | Botão principal, caixa marcada, foco e o que é novo |

- A proporção segue a área, não o nome do painel. Se a lista é a maior parte da janela, ela usa `bg`; se é estreita, usa `surface`.
- 10% é teto, não meta.
- `line` separa. `line_strong` contorna o que é clicável.
- `ok`, `warning` e `danger` só indicam estado, sempre com ícone e texto.
- `accent` não pode ser confundido com nenhum dos três.
- Contraste mínimo nas três superfícies: 4,5:1 em texto e 3:1 em borda de controle. Calcular, não estimar.
- Cor nova entra nos dois temas.

## Tipografia

- Fonte geral e fonte de largura fixa do sistema. Nenhum nome de fonte no código.
- Largura fixa só em dado técnico: versão, commit, tamanho, IP, caminho.
- Escala a partir do tamanho do sistema: título +3 pt, corpo 0, metadado −1 pt. Pesos 400 e 600.
- Números com `tnum` onde o Qt permitir (6.6 ou mais novo). Decimal com vírgula.
- Exceção: o io.legenda usa Sofia Sans Semi Condensed até migrar para nativo.

## Medidas

- Espaço em múltiplos de 4.
- Barra superior 48 px, botão 32 px, campo 32 px, barra de status 28 px.
- Raio de 5 px. Linha de 1 px. Sem sombra.
- O layout aguenta a fonte do sistema 25% maior.

## Peças

- **Botão principal:** um por tela.
- **Seleção na lista:** a linha assume a cor do painel ao lado e se abre para ele, e o nome fica em 600. Sem barra colorida na lateral.
- **Foco:** contorno de 2 px em `accent`, sempre visível no teclado.
- **Aviso passageiro:** só para o que não aparece em outro lugar da tela.
- **Erro:** diz o que houve e o que dá para fazer.
- **Vazio:** uma frase e uma ação.
- **Componente próprio:** cada app tem um, que mostra dado real e só faz sentido nele.

## Movimento

- De 120 a 200 ms, `ease-out`, só em resposta a uma ação.
- Só gira o ícone de trabalho em andamento.
- Respeita a opção do sistema de reduzir animações.

## Texto

- Português, curto e específico. Botão diz o que faz: `Marcar como visto`.
- O app não afirma o que não verificou.
- Sem exclamação, emoji ou frase de propaganda.

## Não entra

- Gradiente, vidro fosco, brilho, sombra.
- Roxo, azul neon e ciano ou azul-claro sobre preto azulado.
- Fundo creme com serifada.
- Barra colorida na lateral de cartão ou linha.
- Botão ou etiqueta em pílula, ícone dentro de círculo colorido.
- Cartão dentro de cartão, grade de cartões iguais.
- Número de enfeite no topo, gráfico sem dado real.
- Rótulo em maiúsculas espaçadas acima do título.
- Botão sem função, dado inventado.
- Cor ou fonte fora dos tokens.

## Conferir antes de entregar

1. Tema claro e escuro, e a janela no tamanho mínimo.
2. Só com o teclado, do começo ao fim.
3. Texto longo, lista vazia, lista grande e sem internet.
4. Contraste calculado e área das cores medida.
5. Trocando o nome e os textos, a tela serviria para qualquer app? Se sim, refazer.
6. Tirar um enfeite.
