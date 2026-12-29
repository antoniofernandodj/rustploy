//! Índice dos arquivos que não são Rust: scripts Luau e JS, templates `.gv`
//! (e o nome antigo `.gvb`, da mesma sintaxe), `index.html` da webui e folhas de estilo.
//!
//! Aqui não há parser de verdade, só leitura linha a linha com regex. Esses
//! arquivos são pequenos e seguem padrões regulares (`function x(`,
//! `local function x(`, `Alpine.data("x", …)`, `on_click = handler(…)`), e o
//! que interessa deles é pouco: o comentário de cabeçalho, as funções com o
//! comentário logo acima e, nos templates, quem chama quem.

use crate::summarize;
use regex::Regex;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::sync::LazyLock;

pub const EXTENSIONS: &[&str] = &["luau", "js", "gv", "gvb", "html", "gss", "css"];

/// Uma linha de notação por tipo de arquivo, para o cabeçalho da área.
pub fn notation(ext: &str) -> Option<&'static str> {
    Some(match ext {
        "luau" => {
            "> Luau: `function x(a)` = global (handler que o `.gv` chama pelo nome), \
             `local x(a)` = privada, `function M.x(a)` = exportada pelo módulo.\n"
        }
        // `.gvb` foi o nome da sintaxe nova enquanto ela convivia com o `.gv`
        // em XML; desde o glacier-ui 0.169 o `.gv` É essa sintaxe.
        "gv" | "gvb" => {
            "> `.gv`: `<app>`/`<screen>`/`<component>`, `props`, `imports` (`link(rel = import)`), \
             `usa` (componentes instanciados), `script`, `telas` (as `screen(name = …)` do app), \
             `views` (valores de `@view ==`), `abas` (valores de `@tab`/`@*_tab`), `handlers` \
             (`on_*` e `action`, funções Luau) e `motor` (ações do glacier: `window.close`…).\n"
        }
        "js" => {
            "> JS: `Alpine.store/data(\"x\")` abre um bloco com seus métodos indentados; \
             `get:` lista os getters; `function x(a)` = função de módulo.\n"
        }
        "html" => {
            "> HTML: `seções` = comentários `── X ──`; `x-data` = componentes Alpine; \
             `chama` = métodos usados em `@click`/`@submit`/….\n"
        }
        _ => return None,
    })
}

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("regex do indexer")
}

// ── Descrição do arquivo (comentário de cabeçalho) ───────────────────────────

/// Primeira frase do comentário que abre o arquivo, sem o prefixo
/// `nome.ext — ` que vários arquivos repetem.
pub fn describe(path: &str, text: &str) -> Option<String> {
    let ext = path.rsplit('.').next().unwrap_or("");
    let lines = match ext {
        "luau" => line_comment_header(text, "--", &["--!"]),
        "js" => {
            let l = line_comment_header(text, "//", &[]);
            if l.is_empty() {
                block_comment_header(text, "/*", "*/")
            } else {
                l
            }
        }
        "gv" | "gvb" => line_comment_header(text, "//", &[]),
        "gss" | "css" => block_comment_header(text, "/*", "*/"),
        "html" => block_comment_header(text, "<!--", "-->"),
        _ => return None,
    };
    let name = path.rsplit('/').next().unwrap_or(path);
    let mut lines = lines;
    if let Some(first) = lines.first_mut()
        && first.contains(name)
        && let Some((_, rest)) = first.split_once(" — ")
    {
        *first = rest.to_owned();
    }
    summarize(
        lines
            .iter()
            .map(|l| l.trim_matches(|c: char| c == '─' || c.is_whitespace())),
    )
}

/// Linhas do primeiro bloco de comentários de linha (`--`, `//`) no topo.
fn line_comment_header(text: &str, marker: &str, skip: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines().map(str::trim) {
        // Diretivas (`--!strict`) e linhas em branco antes do comentário.
        if skip.iter().any(|s| line.starts_with(s)) || (line.is_empty() && out.is_empty()) {
            continue;
        }
        match line.strip_prefix(marker) {
            Some(rest) => out.push(rest.trim().to_owned()),
            None => break,
        }
    }
    out
}

/// Conteúdo do primeiro comentário de bloco (`/* */`, `<!-- -->`) do arquivo,
/// desde que só haja preâmbulo (`<!doctype>`, `<html>`, `<head>`, `<meta>`) antes dele.
fn block_comment_header(text: &str, open: &str, close: &str) -> Vec<String> {
    let Some(start) = text.find(open) else {
        return Vec::new();
    };
    let before = &text[..start];
    let preamble_ok = before.lines().map(str::trim).all(|l| {
        l.is_empty()
            || ["<!doctype", "<html", "<head", "<meta", "<title"]
                .iter()
                .any(|p| l.to_lowercase().starts_with(p))
    });
    if !preamble_ok {
        return Vec::new();
    }
    let body = &text[start + open.len()..];
    let body = &body[..body.find(close).unwrap_or(body.len())];
    body.lines()
        .map(|l| l.trim().trim_start_matches('*').trim().to_owned())
        .collect()
}

// ── Símbolos ─────────────────────────────────────────────────────────────────

pub fn render(path: &str, text: &str) -> String {
    if path.ends_with(".vm.luau") {
        let commands = vm_commands(text);
        let mut out = render_luau(text);
        if !commands.is_empty() {
            let _ = writeln!(out, "comandos: {}", commands.join(", "));
        }
        return out;
    }
    match path.rsplit('.').next().unwrap_or("") {
        "luau" => render_luau(text),
        "js" => render_js(text),
        "gv" | "gvb" => render_gvb(text),
        "html" => render_html(text),
        _ => String::new(),
    }
}

/// Junta os comentários consecutivos logo acima de uma definição.
#[derive(Default)]
struct PendingDoc(Vec<String>);

impl PendingDoc {
    fn feed(&mut self, line: &str, markers: &[&str]) -> bool {
        let t = line.trim();
        for m in markers {
            if let Some(rest) = t.strip_prefix(m) {
                self.0.push(rest.trim_end_matches("*/").trim().to_owned());
                return true;
            }
        }
        false
    }

    fn take(&mut self) -> Option<String> {
        let lines = std::mem::take(&mut self.0);
        summarize(lines.iter().map(String::as_str))
    }
}

fn with_doc(out: &mut String, body: String, doc: Option<String>) {
    match doc {
        Some(d) => {
            let _ = writeln!(out, "{body} — {d}");
        }
        None => {
            let _ = writeln!(out, "{body}");
        }
    }
}

/// `a: string, b: number?` → `a, b`; `kind = "info"` → `kind`.
fn param_names(params: &str) -> String {
    params
        .split(',')
        .map(|p| p.split([':', '=']).next().unwrap_or("").trim())
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

static LUAU_FN: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(local\s+)?function\s+([\w.:]+)\s*\(([^)]*)\)"));
static LUAU_ASSIGN_FN: LazyLock<Regex> =
    LazyLock::new(|| re(r"^([\w.]+)\s*=\s*function\s*\(([^)]*)\)"));
static LUAU_TYPE: LazyLock<Regex> = LazyLock::new(|| re(r"^export\s+type\s+(\w+)"));

fn render_luau(text: &str) -> String {
    let mut out = String::new();
    let mut doc = PendingDoc::default();
    let mut types = Vec::new();
    for line in text.lines() {
        if line.starts_with("--!") {
            continue;
        }
        // Só nível 0: comentários e funções indentados são detalhe de
        // implementação de outra função.
        if line.starts_with("--") {
            doc.feed(line, &["--"]);
            continue;
        }
        if let Some(c) = LUAU_FN.captures(line) {
            let kw = if c.get(1).is_some() {
                "local"
            } else {
                "function"
            };
            with_doc(
                &mut out,
                format!("{kw} {}({})", &c[2], param_names(&c[3])),
                doc.take(),
            );
        } else if let Some(c) = LUAU_ASSIGN_FN.captures(line) {
            with_doc(
                &mut out,
                format!("function {}({})", &c[1], param_names(&c[2])),
                doc.take(),
            );
        } else if let Some(c) = LUAU_TYPE.captures(line) {
            types.push(c[1].to_owned());
            doc.take();
        } else {
            doc.take();
        }
    }
    if !types.is_empty() {
        let _ = writeln!(out, "types: {}", types.join(", "));
    }
    out
}

static JS_CONTAINER: LazyLock<Regex> = LazyLock::new(|| {
    re(r#"^(\s*)(?:Alpine\.(store|data)\(\s*"(\w+)"\s*,|(?:export\s+)?class\s+(\w+))"#)
});
static JS_TOP_FN: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:export\s+)?(?:async\s+)?function\s*\*?\s*(\w+)\s*\(([^)]*)\)"));
static JS_TOP_ARROW: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^(?:export\s+)?const\s+(\w+)\s*=\s*(?:async\s*)?(?:\(([^)]*)\)|(\w+))\s*=>")
});
static JS_METHOD: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(\s+)(?:async\s+)?(\w+)\s*\(([^)]*)\)\s*\{\s*$"));
static JS_GETTER: LazyLock<Regex> = LazyLock::new(|| re(r"^(\s+)get\s+(\w+)\s*\(\)"));

const JS_KEYWORDS: &[&str] = &[
    "if", "for", "while", "switch", "catch", "function", "return", "with",
];

fn render_js(text: &str) -> String {
    let mut out = String::new();
    let mut doc = PendingDoc::default();
    // Indentação esperada dos métodos do bloco Alpine/classe aberto.
    let mut member_indent: Option<usize> = None;
    let mut getters: Vec<String> = Vec::new();

    fn flush(out: &mut String, getters: &mut Vec<String>, indent: Option<usize>) {
        if !getters.is_empty() {
            let pad = " ".repeat(indent.unwrap_or(0));
            let _ = writeln!(out, "{pad}get: {}", getters.join(", "));
            getters.clear();
        }
    }

    for line in text.lines() {
        if doc.feed(line, &["//", "/**", "*/", "* ", "*"]) {
            continue;
        }
        if let Some(c) = JS_CONTAINER.captures(line) {
            flush(&mut out, &mut getters, member_indent);
            let indent = c[1].len();
            let head = match (c.get(2), c.get(3), c.get(4)) {
                (Some(kind), Some(name), _) => {
                    format!("Alpine.{}(\"{}\")", kind.as_str(), name.as_str())
                }
                (_, _, Some(class)) => format!("class {}", class.as_str()),
                _ => unreachable!(),
            };
            with_doc(
                &mut out,
                format!("{}{head}", " ".repeat(indent)),
                doc.take(),
            );
            member_indent = Some(indent + 2);
        } else if let Some(c) = JS_TOP_FN.captures(line) {
            flush(&mut out, &mut getters, member_indent);
            member_indent = None;
            with_doc(
                &mut out,
                format!("function {}({})", &c[1], param_names(&c[2])),
                doc.take(),
            );
        } else if let Some(c) = JS_TOP_ARROW.captures(line) {
            flush(&mut out, &mut getters, member_indent);
            member_indent = None;
            let params = c
                .get(2)
                .or(c.get(3))
                .map(|m| param_names(m.as_str()))
                .unwrap_or_default();
            with_doc(&mut out, format!("const {}({params})", &c[1]), doc.take());
        } else if let Some(c) = JS_GETTER.captures(line)
            && Some(c[1].len()) == member_indent
        {
            getters.push(c[2].to_owned());
            doc.take();
        } else if let Some(c) = JS_METHOD.captures(line)
            && Some(c[1].len()) == member_indent
            && !JS_KEYWORDS.contains(&&c[2])
        {
            with_doc(
                &mut out,
                format!("{}{}({})", &c[1], &c[2], param_names(&c[3])),
                doc.take(),
            );
        } else {
            doc.take();
        }
    }
    flush(&mut out, &mut getters, member_indent);
    out
}

static GVB_ROOT: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\s*(app|screen|component)\b"));
static GVB_SCREEN_TITLE: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?m)^\s*screen\([^)]*\btitle = "?([^",)]+)"#));
static GVB_SCREEN_NAME: LazyLock<Regex> = LazyLock::new(|| re(r"\bscreen\([^)]*\bname = (\w+)"));
static GVB_PROP: LazyLock<Regex> = LazyLock::new(|| re(r"\bprop\([^)]*?\bname = (\w+)"));
/// O bloco `props { … }`: a forma enxuta (`nome: tipo = padrão`) só vale dentro dele.
static GVB_PROPS_BLOCK: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?ms)^\s*props \{\n(.*?)^\s*\}[ \t]*$"));
static GVB_PROP_TYPED: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\s*(\w+): "));
static GVB_IMPORT: LazyLock<Regex> =
    LazyLock::new(|| re(r"\blink\([^)]*\brel = import[^)]*\bas = ([\w-]+)"));
static GVB_SCRIPT: LazyLock<Regex> =
    LazyLock::new(|| re(r#"\bscript\([^)]*\bsrc = "?([^",)\s]+)"#));
static GVB_VIEW: LazyLock<Regex> = LazyLock::new(|| re(r#"@view\s*==\s*"(\w+)""#));
static GVB_TAB: LazyLock<Regex> = LazyLock::new(|| {
    re(r#"@\w*tab\s*==\s*"(\w+)"|\bif = @\w*tab,\s*equals = "?(\w+)"#)
});
/// Componente instanciado: `ProjectCard(…)`/`Sidebar {` (PascalCase) ou um
/// builtin com hífen (`rp-badge(…)`), no começo da linha.
static GVB_USES: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^\s*([A-Z]\w*|[a-z]\w*(?:-\w+)+)\s*[({]"));
/// `on_click = salvar(@id)` / `action = nav_a`. O `:` antes exclui a ligação
/// `:action = t("…")` (o rótulo de um botão, não uma ação). O nome vem com os
/// pontos (`window.close`) para separar as ações do motor dos handlers Luau.
static GVB_HANDLER: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?:^|[^:\w])(?:on_\w+|action) = ([A-Za-z_](?:[\w.:]*\w)?)")
});

/// As ações que o motor resolve em Rust, sem handler Luau: cópia de
/// `EMBUTIDAS` em `glacier-ui/src/handlers.rs` (o `.gv` as chama como
/// `window.close()`, `open("chave")`, `app:drawer::toggle:menu`). Uma que
/// faltar aqui só aparece em `handlers` em vez de `motor` — e a conferência
/// do índice (handler sem função Luau) mostra qual.
const ACOES_DO_MOTOR: &[&str] = &[
    "window", "field", "tray", "notifications", "dialog", "style", "open", "clipboard",
    "textarea_end", "textarea_top", "whatsthis", "audio", "app", "rules", "form",
];

fn e_acao_do_motor(nome: &str) -> bool {
    let prefixo = nome.split(['.', ':']).next().unwrap_or(nome);
    // `tags.reload()` refaz a consulta `tags` do ViewModel (`queries`).
    ACOES_DO_MOTOR.contains(&prefixo) || nome.ends_with(".reload")
}

/// Tira os comentários (`//` e `/* */`) de um `.gvb` sem tocar no que está dentro
/// de uma string (`"…"`, `"""…"""`, `l"""…"""`): um `https://` ou um CSS num
/// `style """…"""` não é comentário, e um comentário que cita `on_click = x` não
/// é um handler.
fn strip_gvb_comments(text: &str) -> String {
    let cs: Vec<char> = text.chars().collect();
    let starts = |i: usize, s: &str| s.chars().enumerate().all(|(k, c)| cs.get(i + k) == Some(&c));
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < cs.len() {
        if starts(i, "//") {
            while i < cs.len() && cs[i] != '\n' {
                i += 1;
            }
        } else if starts(i, "/*") {
            i += 2;
            while i < cs.len() && !starts(i, "*/") {
                i += 1;
            }
            i = (i + 2).min(cs.len());
        } else if starts(i, "\"\"\"") || starts(i, "l\"\"\"") {
            let open = if cs[i] == 'l' { 4 } else { 3 };
            out.extend(&cs[i..i + open]);
            i += open;
            while i < cs.len() && !starts(i, "\"\"\"") {
                out.push(cs[i]);
                i += 1;
            }
        } else if cs[i] == '"' {
            out.push('"');
            i += 1;
            while i < cs.len() && cs[i] != '"' {
                if cs[i] == '\\' && i + 1 < cs.len() {
                    out.push(cs[i]);
                    i += 1;
                }
                out.push(cs[i]);
                i += 1;
            }
            if i < cs.len() {
                out.push('"');
                i += 1;
            }
        } else {
            out.push(cs[i]);
            i += 1;
        }
    }
    out
}

/// O conteúdo de cada string (`"…"`, `"""…"""`) trocado por espaços, aspas
/// mantidas: um texto de tela que cita `on_click = x` não é um handler. Só para
/// o que nunca mora numa string (handlers, componentes usados); `views` e
/// `script` leem o valor de dentro das aspas.
fn blank_strings(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find('"') {
        out.push_str(&rest[..i]);
        let triple = rest[i..].starts_with("\"\"\"");
        let quote = if triple { "\"\"\"" } else { "\"" };
        out.push_str(quote);
        let body = &rest[i + quote.len()..];
        // Num `"…"` simples, `\"` não fecha a string.
        let end = if triple {
            body.find(quote)
        } else {
            let mut escaped = false;
            body.char_indices().find_map(|(k, c)| {
                let fecha = c == '"' && !escaped;
                escaped = c == '\\' && !escaped;
                fecha.then_some(k)
            })
        };
        let Some(end) = end else {
            out.push_str(&" ".repeat(body.len()));
            return out;
        };
        out.extend(body[..end].chars().map(|c| if c == '\n' { '\n' } else { ' ' }));
        out.push_str(quote);
        rest = &body[end + quote.len()..];
    }
    out.push_str(rest);
    out
}

/// Os handlers de um `.gv`: (do app, isto é, funções Luau; ações do motor).
/// Os do app saem sem o argumento (`project_tab:env` → `project_tab`). É o
/// mesmo par das linhas `handlers:`/`motor:` do índice, e o que a checagem
/// `check_handlers` do main.rs cruza com as funções Luau.
pub fn gv_handlers(text: &str) -> (Vec<String>, Vec<String>) {
    split_handlers(&blank_strings(&strip_gvb_comments(text)))
}

/// `code` = o `.gv` sem comentários e com as strings em branco.
fn split_handlers(code: &str) -> (Vec<String>, Vec<String>) {
    let all: BTreeSet<String> = GVB_HANDLER
        .captures_iter(code)
        .map(|c| c[1].to_owned())
        .collect();
    // `window.close`, `open`, `app:drawer::toggle`…: ações do motor, que não
    // existem em Luau — numa linha própria, para `handlers` ser só o que um
    // `grep "function nome"` em views/scripts acha.
    let (app, motor): (Vec<String>, Vec<String>) =
        all.into_iter().partition(|h| !e_acao_do_motor(h));
    let app: BTreeSet<String> = app
        .into_iter()
        .map(|h| h.split(':').next().unwrap_or(&h).to_owned())
        .collect();
    (app.into_iter().collect(), motor)
}

/// Os comandos de um ViewModel (`.vm.luau`): as chaves um nível abaixo de
/// `commands = {`, que o `.gv` dono chama como se fossem handlers. Lê o recuo
/// que o `glacier fmt` produz.
pub fn vm_commands(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut indent = None; // recuo da linha `commands = {`
    let mut filho = None; // recuo das chaves de dentro: o da primeira linha depois dela
    for line in text.lines() {
        let trimmed = line.trim_start();
        let spaces = line.len() - trimmed.len();
        match indent {
            None if trimmed.starts_with("commands = {") => indent = Some(spaces),
            None => {}
            Some(_) if trimmed.is_empty() => {}
            Some(base) if spaces <= base && trimmed.starts_with('}') => break,
            Some(base) if spaces > base => {
                let nivel = *filho.get_or_insert(spaces);
                if spaces == nivel
                    && let Some((name, _)) = trimmed.split_once(" = ")
                    && name.chars().all(|c| c.is_alphanumeric() || c == '_')
                {
                    out.push(name.to_owned());
                }
            }
            Some(_) => {}
        }
    }
    out
}

/// O corpo do `viewmodel { … }` escrito no próprio `.gv` (as linhas entre a abertura e o `}` do mesmo recuo).
pub fn gv_viewmodel_inline(text: &str) -> Option<String> {
    let mut dentro: Option<usize> = None;
    let mut corpo = String::new();
    for line in text.lines() {
        let trimmed = line.trim_start();
        let spaces = line.len() - trimmed.len();
        match dentro {
            None if trimmed == "viewmodel {" => dentro = Some(spaces),
            None => {}
            Some(base) if spaces == base && trimmed == "}" => return Some(corpo),
            Some(_) => {
                corpo.push_str(line);
                corpo.push('\n');
            }
        }
    }
    None
}

/// O `src` do `viewmodel(src = "…")` de um `.gv`.
pub fn gv_viewmodel(text: &str) -> Option<String> {
    let rest = &text[text.find("viewmodel(src = \"")? + "viewmodel(src = \"".len()..];
    Some(rest[..rest.find('"')?].to_owned())
}

/// Funções globais de um `.luau` (as que um `.gv` pode chamar pelo nome):
/// `function nome(` e `nome = function(` no nível 0, sem `M.`/`obj:`.
pub fn luau_globals(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some(c) = LUAU_FN.captures(line) {
            if c.get(1).is_none() && !c[2].contains(['.', ':']) {
                out.push(c[2].to_owned());
            }
        } else if let Some(c) = LUAU_ASSIGN_FN.captures(line)
            && !c[1].contains('.')
        {
            out.push(c[1].to_owned());
        }
    }
    out
}

fn render_gvb(text: &str) -> String {
    let mut out = String::new();
    let text = strip_gvb_comments(text);
    let code = blank_strings(&text);
    if let Some(c) = GVB_ROOT.captures(&text) {
        match (&c[1], GVB_SCREEN_TITLE.captures(&text)) {
            ("screen", Some(t)) => {
                let _ = writeln!(out, "<screen \"{}\">", &t[1]);
            }
            (root, _) => {
                let _ = writeln!(out, "<{root}>");
            }
        }
    }
    // Primeiro grupo que casou (`@x == "v"` ou `if = @x, equals = v`).
    let list_in = |re: &Regex, sorted: bool, source: &str| -> Vec<String> {
        let mut v: Vec<String> = re
            .captures_iter(source)
            .filter_map(|c| c.iter().skip(1).flatten().next().map(|m| m.as_str().to_owned()))
            .collect();
        if sorted {
            v = v.into_iter().collect::<BTreeSet<_>>().into_iter().collect();
        } else {
            let mut seen = BTreeSet::new();
            v.retain(|x| seen.insert(x.clone()));
        }
        v
    };
    // As duas formas convivem: `prop(name = x)` e, em `props { … }`, `x: tipo`.
    let props_in = |source: &str| -> Vec<String> {
        let mut names = list_in(&GVB_PROP, false, source);
        for block in GVB_PROPS_BLOCK.captures_iter(source) {
            names.extend(list_in(&GVB_PROP_TYPED, false, &block[1]));
        }
        names
    };
    let handlers = split_handlers(&code);
    for (label, items) in [
        ("props", props_in(&code)),
        ("imports", list_in(&GVB_IMPORT, true, &code)),
        ("usa", list_in(&GVB_USES, true, &code)),
        ("script", list_in(&GVB_SCRIPT, false, &text)),
        ("telas", list_in(&GVB_SCREEN_NAME, false, &code)),
        ("views", list_in(&GVB_VIEW, false, &text)),
        ("abas", list_in(&GVB_TAB, false, &text)),
        ("handlers", handlers.0),
        ("motor", handlers.1),
    ] {
        if !items.is_empty() {
            let _ = writeln!(out, "{label}: {}", items.join(", "));
        }
    }
    out
}

static HTML_SECTION: LazyLock<Regex> = LazyLock::new(|| re(r"<!--\s*──\s*([^─]+?)\s*─"));
static HTML_XDATA: LazyLock<Regex> = LazyLock::new(|| re(r#"x-data="(\w+)""#));
static HTML_EVENT: LazyLock<Regex> = LazyLock::new(|| re(r#"@[\w.-]+="([^"]*)""#));
static CALL: LazyLock<Regex> = LazyLock::new(|| re(r"(\w+)\s*\("));

fn render_html(text: &str) -> String {
    let mut out = String::new();
    let sections: Vec<String> = HTML_SECTION
        .captures_iter(text)
        .map(|c| c[1].trim().to_owned())
        .collect();
    let xdata: BTreeSet<String> = HTML_XDATA
        .captures_iter(text)
        .map(|c| c[1].to_owned())
        .collect();
    let calls: BTreeSet<String> = HTML_EVENT
        .captures_iter(text)
        .flat_map(|c| {
            CALL.captures_iter(&c[1])
                .map(|m| m[1].to_owned())
                .collect::<Vec<_>>()
        })
        .filter(|name| !JS_KEYWORDS.contains(&name.as_str()))
        .collect();
    for (label, items) in [
        ("seções", sections),
        ("x-data", xdata.into_iter().collect()),
        ("chama", calls.into_iter().collect()),
    ] {
        if !items.is_empty() {
            let _ = writeln!(out, "{label}: {}", items.join(", "));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gvb_ignora_comentarios_mas_nao_strings() {
        let src = r#"// Cabeçalho do arquivo.
// segunda linha
component {
  // on_click = fantasma
  resources {
    link(rel = import, href = "components/nav_item.gvb", as = NavItem)
    style """
      .a { color: red; } // não é comentário aqui? é CSS: fica
    """
  }
  button(on_click = salvar:@id, text = "https://x // y")
  NavItem(label = A, action = nav_a)
  if @view == "deployments" { x }
  ServiceLogsTab(if = @tab, equals = logs)
  if @proj_tab == "env" { y }
  prop(name = zzz)
  script(src = "scripts/a.luau")
}
"#;
        let r = render_gvb(src);
        assert!(r.starts_with("<component>\n"), "{r}");
        assert!(r.contains("imports: NavItem"), "{r}");
        assert!(r.contains("handlers: nav_a, salvar"), "{r}");
        assert!(!r.contains("fantasma"), "{r}");
        assert!(r.contains("views: deployments"), "{r}");
        assert!(r.contains("abas: logs, env"), "{r}");
        assert!(r.contains("script: scripts/a.luau"), "{r}");
        assert!(r.contains("props: zzz"), "{r}");
        assert_eq!(
            describe("views/x.gvb", src).as_deref(),
            Some("Cabeçalho do arquivo.")
        );
    }

    #[test]
    fn gvb_app_lista_as_telas() {
        let r = render_gvb("app(id = x) {\n  screen(name = main, initial = true, title = Rustploy) { }\n  screen(name = log, src = \"log.gvb\")\n}\n");
        assert!(r.starts_with("<app>\n"), "{r}");
        assert!(r.contains("telas: main, log"), "{r}");
    }

    /// Um `.gv` na sintaxe atual (cópia reduzida de project_card.component.gv):
    /// é o caso que o parser XML antigo deixava vazio.
    #[test]
    fn gv_atual_tem_descricao_props_usa_e_handlers() {
        let src = r#"// Card de projeto da grade de Projetos: nome e ações.
//
// Segundo parágrafo, fora do resumo.
component {
  props {
    prop(name = id)
    prop(name = description_short, default = "")
    compacto: bool = false
    linhas: { [string]: any } = {}
    ao_abrir: action
  }
  state {
    filtro: string = ""
  }

  if @filler == "1" {
    column(class = u-fill)
  } else {
    column(class = card) {
      // on_click = comentado_nao_conta
      rp-badge(color = warn, label = "x")
      popover(:value = @key, placement = bottom) {
        text("@description_short", slot = anchor)
      }
      ProjectCard(spread = @c)
      button(t("common.open"), on_click = open_project(@id))
      button(t("common.remove"), on_click = delete_project(@id))
      text("on_click = dentro_de_string_nao_conta")
      button(:action = t("common.copy"), on_click = window.close())
      button("x", on_click = tags.reload())
      item(on_click = tray.open())
      TabButton(action = project_tab:env)
      TabButton(action = project_tab:jobs)
      button(on_click = open("url_chave"), on_press = app:drawer::toggle:menu)
    }
  }
}
"#;
        assert_eq!(
            describe("views/components/project_card.component.gv", src).as_deref(),
            Some("Card de projeto da grade de Projetos: nome e ações.")
        );
        let r = render("views/components/project_card.component.gv", src);
        assert!(r.starts_with("<component>\n"), "{r}");
        assert!(r.contains("props: id, description_short, compacto, linhas, ao_abrir\n"), "{r}");
        assert!(r.contains("usa: ProjectCard, TabButton, rp-badge\n"), "{r}");
        // `handler:arg` vira só o handler, uma vez.
        assert!(r.contains("handlers: delete_project, open_project, project_tab\n"), "{r}");
        // `:action` é ligação de rótulo; ações do motor vão para `motor`.
        assert!(
            r.contains("motor: app:drawer::toggle:menu, open, tags.reload, tray.open, window.close\n"),
            "{r}"
        );
        assert!(!r.contains(", t,") && !r.contains(" t\n"), "{r}");
        assert!(!r.contains("comentado_nao_conta"), "{r}");
        assert!(!r.contains("dentro_de_string"), "{r}");
        // `popover`, `button`, `text`… são primitivas, não componentes do app.
        assert!(!r.contains("popover") && !r.contains("button"), "{r}");
    }

    /// O XML antigo não é mais reconhecido: sai vazio, e é isso que a
    /// checagem `check_parsers` do main.rs transforma em erro.
    #[test]
    fn gv_em_xml_antigo_sai_vazio() {
        let src = "<!-- Tela velha. -->\n<component>\n  <prop name=\"x\"/>\n  <button on_click=\"salvar\"/>\n</component>\n";
        assert_eq!(describe("views/velha.gv", src), None);
        assert_eq!(render("views/velha.gv", src).trim(), "");
    }

    #[test]
    fn comandos_do_viewmodel_inline_no_gv() {
        let gv = "component {\n  viewmodel {\n    return {\n      state = { a = \"\" },\n      commands = {\n        add = function(vm) end,\n        save = {\n          run = function(vm)\n            local x = 1\n          end,\n        },\n      },\n    }\n  }\n  column { }\n}\n";
        let corpo = gv_viewmodel_inline(gv).unwrap();
        assert_eq!(vm_commands(&corpo), ["add", "save"]);
    }

    #[test]
    fn comandos_de_viewmodel_sao_as_chaves_de_commands() {
        let vm = "return viewmodel {\n    state = { a = \"\" },\n    commands = {\n        add = {\n            run = function(vm)\n                local x = 1\n            end,\n        },\n        remove = function(vm) end,\n    },\n}\n";
        assert_eq!(vm_commands(vm), ["add", "remove"]);
        assert_eq!(
            gv_viewmodel("viewmodel(src = \"x.vm.luau\")").as_deref(),
            Some("x.vm.luau")
        );
    }
}

