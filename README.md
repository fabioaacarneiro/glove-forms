# Glove Forms

O desenhador das telas dos apps do [Glove OS](https://github.com/fabioaacarneiro/glove): `gforms`.

As telas são arquivos `.gform`: XML com tags em português (`<tela>`, `<grade>`, `<campo>`,
`<botao>`…), lidos pelo mesmo carregador que os apps usam (`glove_ui::form`, na
[glove-ui](https://github.com/fabioaacarneiro/glove-ui)). O app pega cada componente pelo `id`
e reage a ele no próprio código, em Rust.

```
gforms [tela.gform]
```

- **Paleta** à esquerda: clique para pôr o componente dentro do contêiner selecionado (ou depois
  da seleção), ou arraste para o lugar que a linha azul mostra.
- **Tela** no meio, desenhada como o app vai ter: clique para selecionar, arraste para mover,
  puxe a alça da direita para mudar a largura. **Testar** deixa usar a tela de verdade.
- **Inspetor** à direita: os atributos do componente. Cada mudança muda só aquele trecho do
  texto: os comentários, a ordem e a indentação ficam como estavam.
- Desfazer e Refazer (Ctrl+Z, Ctrl+Shift+Z), Apagar (Delete), Salvar (Ctrl+S).
- **Abrir no Glove Code** abre o mesmo arquivo no editor; o que for salvo lá aparece aqui na
  hora (e o Glove Code mostra a tela ao lado do XML, com o botão Abrir no Glove Forms).

Um projeto novo com tela já pronta: no Glove Code, Arquivo ▸ Novo Projeto ▸ Rust ▸ Glove Forms.

## Instalar

No Glove OS ele vem do repositório apt do sistema (`sudo apt install glove-forms`). Em outro
Debian/Ubuntu com Wayland, o `.deb` fica nas [releases](https://github.com/fabioaacarneiro/glove-forms/releases).

## Construir

```
git clone --recursive https://github.com/fabioaacarneiro/glove-forms
cd glove-forms
cargo run --release -- ui/crates/ui/examples/forms/cadastro.gform
sh packaging/deb.sh      # o .deb em pacotes/
```

Licença GPL-3.0-or-later.
