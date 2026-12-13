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
luau-lsp analyze --base-luaurc=.luaurc \
    --definitions=views/scripts/glacier.d.luau \
    --definitions=views/scripts/ctx.d.luau \
    $(find views -name '*.luau' ! -name '*.d.luau' | sort)

echo "==> glacier check --tipos-check"
glacier check --tipos-check >/dev/null

echo "==> glacier check --sem-ctx (só achado novo falha)"
found=$(mktemp)
trap 'rm -f "$found"' EXIT
# Sem a pasta e sem o número da linha, para a lista não mudar a cada edição.
# `--sem-ctx`: o app fechou o `ctx` global — todo `ctx` em Luau das views e
# toda leitura de `.gv` sem dono é achado (glacier-cli >= 0.37).
glacier check --sem-ctx 2>&1 \
    | sed -n "s#^.*/rustploy-gui/\(views/[^:]*\):[0-9]*: #\1: #p" \
    | LC_ALL=C sort >"$found"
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
echo "ok ($(wc -l <"$found") achados antigos)"
