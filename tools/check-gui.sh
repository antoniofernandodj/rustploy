#!/bin/sh
# Conferências estáticas do app (docs/plano-tipagem-viewmodel-sintaxe.md, F0):
# luau-lsp sem nenhum aviso, ctx.d.luau em dia e nenhum achado NOVO do
# `glacier check` além dos registrados em tools/glacier-check.baseline.
# `--update` regrava a lista-base (só para quando um achado antigo some).
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root/rustploy-gui"
baseline="$root/tools/glacier-check.baseline"

echo "==> lista ligada a prop (o widget não a enxerga: abre vazio)"
bad=0
for f in $(find views -name '*.gv'); do
    for k in $(sed -n 's/.*::options = @\([a-z_0-9]*\).*/\1/p' "$f"); do
        if grep -qE "prop\(name = $k([,)])" "$f"; then
            echo "$f: '$k' é prop; ligue a lista direto à chave do ctx"
            bad=1
        fi
    done
done
[ "$bad" = 0 ]

echo "==> luau-lsp analyze"
# shellcheck disable=SC2046
luau-lsp analyze --platform=standard --base-luaurc=.luaurc \
    --definitions=views/scripts/glacier.d.luau \
    --definitions=views/scripts/ctx.d.luau \
    $(find views -name '*.luau' ! -name '*.d.luau' | sort)

echo "==> glacier check --tipos-check + ViewModels escritos no .gv"
# `--vm-inline`: o `viewmodel { … }` de dentro do `.gv` vira `.luau` (mesmas
# linhas, `require` relativo reapontado) para o luau-lsp conferir também.
inline=$(mktemp -d)
glacier check --tipos-check --vm-inline "$inline" >/dev/null
# shellcheck disable=SC2046
luau-lsp analyze --platform=standard --base-luaurc=.luaurc \
    --definitions=views/scripts/glacier.d.luau \
    --definitions=views/scripts/ctx.d.luau \
    $(find "$inline" -name '*.luau' | sort)
rm -rf "$inline"

echo "==> any no Luau (só pode descer; docs/plano-tipagem-viewmodel-sintaxe.md, F3.3)"
# Por pasta, para a regressão apontar onde. `types/` é gerado e não entra.
any_count() {
    find "$@" -name '*.luau' ! -name '*.d.luau' ! -path '*/scripts/types/*' \
        -exec grep -ow any {} + 2>/dev/null | wc -l
}
any_now=$(printf 'domain %s\ninfra %s\nhandlers %s\npresentation %s\nsupport %s\nviewmodels %s\n' \
    "$(any_count views/scripts/domain)" "$(any_count views/scripts/infra)" \
    "$(any_count views/scripts/handlers)" "$(any_count views/scripts/presentation)" \
    "$(any_count views/scripts/support)" \
    "$(find views -name '*.vm.luau' -exec grep -ow any {} + | wc -l)")
any_baseline="$root/tools/luau-any.baseline"
if [ "${1:-}" = "--update" ]; then
    printf '%s\n' "$any_now" >"$any_baseline"
else
    echo "$any_now" | while read -r area count; do
        limit=$(awk -v a="$area" '$1 == a { print $2 }' "$any_baseline")
        if [ "$count" -gt "${limit:-0}" ]; then
            echo "any em $area subiu: $count (limite ${limit:-0}); tipe em vez de any"
            exit 1
        fi
    done
fi

echo "==> glacier check --sem-ctx + --strict (só achado novo falha)"
found=$(mktemp)
trap 'rm -f "$found"' EXIT
# Normaliza: sem a pasta e sem o número da linha, para a lista não mudar a cada
# edição. Os DOIS modos caem na MESMA lista-base — o ratchet é um só, então um
# achado registrado para liberar um modo não abre exceção para o outro.
#
# `--sem-ctx`: o app fechou o `ctx` global — todo `ctx` em Luau das views e toda
# leitura de `.gv` sem dono é achado (glacier-cli >= 0.37).
# `--strict`: acrescenta a classe que não tinha vigia — o modo estrito do `.gss`
# (`set_estrito`), em que propriedade desconhecida deixa de ser aviso e vira erro.
# Um `paddingg:` digitado errado passava batido aqui. Vem desde a glacier-ui
# 0.187.1 com os cinco avisos de `@media`, que chegam pelo motor do app, não pela
# CLI (o `glacier check` é um `cargo run` do projeto).
# `dica:` (ex.: `virtualize`) é sugestão: não reprova no `--strict`, nem aqui.
norm() { sed -n "/: dica: /d; s#^.*/rustploy-gui/\(views/[^:]*\):[0-9]*: #\1: #p"; }
{
    glacier check --sem-ctx 2>&1 | norm
    glacier check --strict 2>&1 | norm
} | LC_ALL=C sort -u >"$found"
if [ "${1:-}" = "--update" ]; then
    cp "$found" "$baseline"
    echo "lista-base regravada: $(wc -l <"$baseline") achados"
    exit 0
fi
new=$(LC_ALL=C comm -23 "$found" "$baseline")
if [ -n "$new" ]; then
    printf 'achados novos do glacier check:\n%s\n' "$new"
    exit 1
fi
echo "ok ($(wc -l <"$found") achados na lista-base, nenhum novo)"
