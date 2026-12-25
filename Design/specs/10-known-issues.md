# 10 · Pendências e inconsistências

Pontos do protótipo para decidir ou corrigir na implementação.

## Bugs visuais
1. **Ícone "+" com cor fixa:** o SVG tem `stroke: #F6F6F6` e `stroke="#FFFFFF"` no inline style, o que ignora o tema e fica invisível no tema claro. Usar `currentColor`. **Resolvido:** o ícone usa `currentColor` e sai na cor do texto do botão (`03-sidebar.md`)
2. **Hover dos arquivos da árvore sem raio.** **Resolvido:** hover e seleção usam a mesma linha (`06-components.md`)
3. **Hover do thumb da scrollbar** (#454545) e **letra do avatar** (#a9b0b8) são hardcoded e não mudam no light. **Resolvido:** o thumb usa o token `--bar-hover`, com valor no light (`01-tokens.md`), e a letra do avatar sai na cor do texto do rodapé, `--tx-2`, que muda com o tema

## Copy
4. O texto vazio de Favoritos fala em "estrela", mas o ícone é um **pin**. **Resolvido:** o texto fala em pin (`03-sidebar.md`)
5. O botão "Importar documento" só leva para a Home. **Resolvido:** abre o seletor de arquivos (`specs/09-entrada.md`, Importação)

## Sem comportamento no protótipo
6. Busca. **Resolvido:** resultados na sidebar (`03-sidebar.md`, "Busca")
7. Cards de ação da Home e "Ver tudo". **Resolvido:** a Home virou a biblioteca, sem cards de ação nem "Ver tudo" (`04-home.md`)
8. Itens do menu Mais (Renomear, Adicionar tag, Abrir pasta no sistema, Mover para lixeira). **Resolvido:** itens e comportamento em `05-document-view.md` e `specs/10-compartilhamento.md`; "Adicionar tag" fica fora da 0.1.0
9. Toolbar do palco: "página 1 de 4 · 100%" é estático (sem paginação nem zoom). **Resolvido:** a página fica no cabeçalho e o zoom, nos botões flutuantes (`05-document-view.md`)
10. Breadcrumb fixo em "Faculdade". **Resolvido:** o caminho fica na janela Informações (`05-document-view.md`)
11. Contagens de projeto e o número "4" ao lado de Projetos são fixos. **Resolvido:** as contagens de projeto vêm do workspace, e o número ao lado de Projetos saiu (`03-sidebar.md`)
12. Fechar menus com clique fora ou Esc. **Resolvido:** os menus fecham com clique fora e com Esc (`05-document-view.md`)
13. Persistência de tema, favoritos e pastas abertas. **Resolvido:** tema, idioma e favoritos persistem; as pastas abertas da árvore não, por decisão do mantenedor (29/11/2026): cada abertura do app começa com a árvore fechada

## Lacunas de fluxo
14. Arquivos fora da timeline não abrem: o leitor continua no último item. **Resolvido:** todo documento abre no leitor (`specs/07-reader.md`)
15. Derivados criados pela conversão não aparecem na árvore da sidebar. **Resolvido:** a sidebar lista de novo quando a conversão termina, e o derivado abre (`specs/08-conversao.md`)
16. Não há UI de timeline nem de diff na v5, mas os tokens e o modelo de dados existem. Decidir se entra. **Resolvido:** fica fora da 0.1.0 (`specs/00-visao-geral.md`, "Fora do escopo"); os tokens continuam reservados
17. Sem estados de loading, erro (ex.: conversão falhou) ou vazio para projetos e recentes. **Resolvido para projetos e recentes:** texto de vazio depois da primeira resposta e erro no toast (`03-sidebar.md`); o erro de conversão fica com a conversão (`specs/08-conversao.md`)
18. Sem animação de entrada ou saída em dropdowns e toast. **Resolvido:** continua sem na 0.1.0, como o protótipo; a animação fica para depois

## Responsividade
19. Grids da Home com colunas fixas (3 e 4): usar auto-fill. **Resolvido:** os grids usam auto-fill (`04-home.md`)
20. A sidebar encolhe, mas não colapsa. **Resolvido:** até 860px de janela ela começa recolhida e abre por cima do conteúdo (`02-layout.md`)
