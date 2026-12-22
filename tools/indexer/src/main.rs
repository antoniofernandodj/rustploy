//! Gera `docs/indice/`: um mapa de arquivos e símbolos pensado para um agente
//! achar "onde está a responsabilidade X" lendo pouco.
//!
//! Nada aqui grava número de linha — ele muda a cada edição e deixaria o índice
//! mentindo. Cada coisa é endereçada por caminho + nome; a linha exata sai de
//! `grep -n "fn nome" <arquivo>` na hora. Assim o índice só muda quando a
//! *estrutura* muda (símbolo criado, renomeado ou apagado).
//!
//! A saída é determinística (caminhos em ordem, itens na ordem de declaração)
//! para não gerar diff sem mudança real. Plano: `docs/arquivo/plano-indice-de-codigo.md`.

mod commands;
mod script;

use quote::ToTokens;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const OUT_DIR: &str = "docs/indice";
/// Índice transversal (não é área de prefixo): ver `commands.rs`.
const COMMANDS_MD: &str = "comandos.md";

/// Áreas do índice de símbolos: (arquivo gerado, título, prefixos cobertos).
/// O primeiro prefixo que casar vence, por isso os mais específicos vêm antes.
const AREAS: &[(&str, &str, &[&str])] = &[
    (
        "daemon-domain.md",
        "daemon: domínio, protocolo e nomes derivados",
        &[
            "rustploy-daemon/crates/daemon/src/domain/",
            "rustploy-daemon/crates/daemon/src/protocol/",
        ],
    ),
    (
        "update-core.md",
        "update-core — atualização comum ao daemon e ao app",
        &["rustploy-shared/update-core/"],
    ),
    (
        "daemon-api.md",
        "daemon: API HTTP, web UI, agente MCP e handlers de Command",
        &["rustploy-daemon/crates/daemon/src/api/"],
    ),
    (
        "daemon-deploy.md",
        "daemon: deploy, jobs, manutenção e ciclo de vida do serviço",
        &[
            "rustploy-daemon/crates/daemon/src/features/deploy/",
            "rustploy-daemon/crates/daemon/src/handlers/jobs/",
            "rustploy-daemon/crates/daemon/src/features/maintenance/",
            "rustploy-daemon/crates/daemon/src/handlers/services/",
        ],
    ),
    (
        "daemon-store.md",
        "daemon: persistência (store/)",
        &["rustploy-daemon/crates/daemon/src/store/"],
    ),
    (
        "daemon-engine.md",
        "daemon: motor de containers (engine/) e ingress (proxy, TLS)",
        &[
            "rustploy-daemon/crates/daemon/src/engine/",
            "rustploy-daemon/crates/daemon/src/features/ingress/",
        ],
    ),
    (
        "daemon-registry.md",
        "daemon: registry embutido e provedores git",
        &[
            "rustploy-daemon/crates/daemon/src/features/registry/",
            "rustploy-daemon/crates/daemon/src/features/git_providers/",
        ],
    ),
    (
        "daemon-features.md",
        "daemon: bancos, IaC, observabilidade, backup, templates e wizard",
        &["rustploy-daemon/crates/daemon/src/features/"],
    ),
    (
        "webui.md",
        "webui (HTML + Alpine.js) servida pelo daemon",
        &["rustploy-daemon/crates/daemon/webui/"],
    ),
    (
        "daemon-core.md",
        "daemon: main, bootstrap, platform (config, eventos, segredos) e o resto",
        &["rustploy-daemon/crates/daemon/"],
    ),
    (
        "gui-handlers.md",
        "rustploy-gui: handlers Luau (as ações que os .gv disparam)",
        &["rustploy-gui/views/scripts/handlers/"],
    ),
    (
        "gui-scripts.md",
        "rustploy-gui: demais scripts Luau (estado, rede, formatação, janelas)",
        &["rustploy-gui/views/scripts/"],
    ),
    (
        "gui-views.md",
        "rustploy-gui: telas e componentes .gv, estilos",
        &["rustploy-gui/views/"],
    ),
    ("gui.md", "rustploy-gui (Rust)", &["rustploy-gui/"]),
    (
        "ui.md",
        "rustploy-ui: componentes .gv genéricos (props, slots) que a gui importa como @rustploy-ui/…",
        &["rustploy-ui/"],
    ),
    ("importer.md", "importer", &["rustploy-daemon/crates/importer/"]),
    ("tools.md", "ferramentas do repositório", &["tools/"]),
];

/// Diretórios de dados que viram uma linha só no INDEX.md.
/// Cada um listado arquivo por arquivo só gastaria token: as páginas de template
/// do site eram ~40% do INDEX.md, um nome por app e repetido nas duas línguas.
const COLLAPSE: &[(&str, &str)] = &[
    (
        "rustploy-gui/.glacier/",
        "cópia da `rustploy-ui` feita pelo `glacier add`, com o commit em `glacier.lock`: não edite; ver `ui.md`",
    ),
    (
        "rustploy-daemon/crates/daemon/templates/blueprints/",
        "catálogo de templates de app (formato Dokploy), compilado pelo build.rs do daemon",
    ),
    (
        "rustploy-docs/src/content/docs/templates/",
        "site de docs (pt): uma página por template de app do catálogo",
    ),
    (
        "rustploy-docs/src/content/docs/en/templates/",
        "site de docs (en): uma página por template de app do catálogo",
    ),
    (
        "rustploy-skills/plugins/rustploy-apps/skills/rustploy-app/templates/",
        "esqueleto de app (backend + frontend) que a skill rustploy-app copia",
    ),
];

/// Diretórios que o INDEX.md lista só por nome, numa linha: a descrição de
/// cada arquivo repetiria um índice que já cobre o diretório melhor.
const NAMES_ONLY: &[(&str, &str)] = &[(
    "rustploy-daemon/crates/daemon/src/api/handlers/",
    "um arquivo por `Command` (exceto `mod.rs`); o que cada um faz está em `comandos.md` e `daemon-api.md`",
)];

/// Documentação de uma dependência que só existe no registry do cargo:
/// (crate, `Cargo.toml` que fixa a versão, [(arquivo, para que serve)]).
/// O caminho sai da versão fixada, então o INDEX.md acompanha um bump sem
/// depender de a crate estar baixada na máquina que roda o indexador.
const EXTERNAL_DOCS: &[(&str, &str, &[(&str, &str)])] = &[(
    "glacier-ui",
    "rustploy-gui/Cargo.toml",
    &[
        ("README.md", "tabela de primitivas e atributos de cada uma (`grep -n '^| `nome`'`)"),
        ("docs/LINGUAGEM.md", "sintaxe do `.gv`: ligações `:attr`, props, expressões, `if`/`each`"),
        ("docs/GSS_MODERNO.md", "o `.gss`: propriedades, estados (`:hover`, `:focus`), variáveis"),
        ("docs/PRIMITIVAS.md", "como as primitivas renderizam e o que custa num quadro"),
        ("docs/BUILTINS.md", "builtins (`badge`, `tabs`…) e quando algo é primitiva"),
        ("docs/TEXTO.md", "`text` × `prose`: texto rico, links, seleção"),
        ("docs/I18N.md", "`t(\"chave\")` e os locales"),
        ("docs/TROUBLESHOOTING.md", "armadilhas conhecidas"),
        ("src/widget.rs", "o render de cada nó (`NodeType::X =>`) — a fonte quando a doc não basta"),
    ],
)];

const BINARY_EXT: &[&str] = &[
    "png", "svg", "webp", "jpg", "jpeg", "gif", "ico", "ttf", "otf", "woff", "woff2",
];

/// Traits cujos métodos são ditados pela própria trait: listar os métodos só
/// gastaria token. Viram uma linha `impl A, B for Tipo`.
const COMMON_TRAITS: &[&str] = &[
    "Display",
    "Debug",
    "From",
    "Into",
    "TryFrom",
    "Default",
    "Clone",
    "Drop",
    "FromStr",
    "Error",
    "PartialEq",
    "Eq",
    "PartialOrd",
    "Ord",
    "Hash",
    "Deref",
    "DerefMut",
    "AsRef",
    "Borrow",
    "Iterator",
    "IntoIterator",
    "Future",
    "Stream",
    "Serialize",
    "Deserialize",
    "Visitor",
    "Service",
    "Body",
    "Send",
    "Sync",
    "Write",
    "Read",
    "AsyncRead",
    "AsyncWrite",
    "IntoResponse",
];

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(errors) => {
            eprintln!("indexer: {OUT_DIR}/ NÃO foi alterado. Corrija e rode de novo:");
            for e in errors {
                eprintln!("  - {e}");
            }
            ExitCode::FAILURE
        }
    }
}

/// Primeiro gera tudo em memória e checa; só grava se nada falhou. Um índice
/// pela metade (parte nova, parte velha) é pior que o anterior inteiro.
fn run() -> Result<(), Vec<String>> {
    let root = repo_root().map_err(|e| vec![e])?;
    let files = tracked_files(&root).map_err(|e| vec![e])?;
    let mut errors = Vec::new();

    // ── 1. Gera e checa ──────────────────────────────────────────────────────
    let mut areas: Vec<(&str, &str, Vec<&String>)> =
        AREAS.iter().map(|(f, t, _)| (*f, *t, Vec::new())).collect();
    for path in files.iter().filter(|p| is_indexed(p)) {
        if let Some(i) = area_of(path) {
            areas[i].2.push(path);
        }
    }
    let mut outputs: Vec<(String, String)> = Vec::new();
    for (i, (file, title, paths)) in areas.iter().enumerate() {
        // Área vazia = prefixo que não casa mais nada (diretório movido ou
        // renomeado): o índice dela sumiria em silêncio.
        if paths.is_empty() {
            errors.push(format!(
                "área `{file}` ficou vazia: nenhum arquivo em {} (diretório movido? ajuste AREAS)",
                AREAS[i].2.join(", ")
            ));
            continue;
        }
        outputs.push((
            file.to_string(),
            render_area(&root, title, paths, &mut errors),
        ));
    }
    check_parsers(&root, &files, &mut errors);
    check_handlers(&root, &files, &mut errors);
    match commands::render(&root, &files) {
        Ok(text) => outputs.push((COMMANDS_MD.into(), text)),
        Err(e) => errors.push(e),
    }
    outputs.push(("INDEX.md".into(), render_index(&root, &files)));
    if !errors.is_empty() {
        return Err(errors);
    }

    // ── 2. Grava ─────────────────────────────────────────────────────────────
    let out = root.join(OUT_DIR);
    fs::create_dir_all(&out).map_err(|e| vec![format!("{OUT_DIR}: {e}")])?;
    for (file, text) in &outputs {
        fs::write(out.join(file), text).map_err(|e| vec![format!("{OUT_DIR}/{file}: {e}")])?;
    }
    // Só depois de tudo gravado: área renomeada/removida não pode deixar um
    // índice velho para trás.
    if let Ok(entries) = fs::read_dir(&out) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.ends_with(".md") && !outputs.iter().any(|(f, _)| *f == name) {
                let _ = fs::remove_file(entry.path());
            }
        }
    }

    // ~4 bytes por token é a estimativa grosseira usual; serve para comparar.
    for (file, text) in &outputs {
        eprintln!(
            "{OUT_DIR}/{file}: {} bytes (~{} tokens)",
            text.len(),
            text.len() / 4
        );
    }
    Ok(())
}

/// Tipos de arquivo lidos por regex: se a maioria sai sem descrição **e** sem
/// símbolo, o formato mudou e o parser não acompanhou. Foi o que aconteceu com
/// o `.gv` quando ele trocou o XML pela sintaxe nova — e o índice passou meses
/// listando 77 telas só pelo nome, sem ninguém notar.
fn check_parsers(root: &Path, files: &[String], errors: &mut Vec<String>) {
    for ext in ["gv", "luau", "js"] {
        let paths: Vec<&String> = files
            .iter()
            .filter(|p| ext_of(p) == ext && area_of(p).is_some())
            .collect();
        let empty = paths
            .iter()
            .filter(|p| {
                let text = fs::read_to_string(root.join(p.as_str())).unwrap_or_default();
                script::describe(p, &text).is_none() && script::render(p, &text).trim().is_empty()
            })
            .count();
        if paths.len() >= 10 && empty * 2 > paths.len() {
            errors.push(format!(
                "{empty} de {} arquivos `.{ext}` saíram sem descrição nem símbolo: \
                 o formato mudou? ajuste o parser em tools/indexer/src/script.rs",
                paths.len()
            ));
        }
    }
}

/// Quantos handlers dos `.gv` podem ficar sem função Luau com o nome antes de
/// o indexador recusar gravar. O normal é zero. Um ou dois podem ser bug do app
/// (quem cuida é o `glacier check`): viram aviso. Três ou mais é o extrator
/// lendo errado. Em 2026-12-04 os defeitos foram `t` (do `:action = t(…)`, 4
/// nomes), `window` (de `window.close()`, uns 10) e `project_tab:env` lido como
/// um nome só (~50): um limite em fração (10%) deixava passar os dois primeiros.
const MAX_HANDLERS_SEM_FUNCAO: usize = 2;

/// Cruza os `handlers:` que o índice vai publicar com as funções globais dos
/// `.luau` do repo (ver `MAX_HANDLERS_SEM_FUNCAO`).
fn check_handlers(root: &Path, files: &[String], errors: &mut Vec<String>) {
    let read = |p: &String| fs::read_to_string(root.join(p)).unwrap_or_default();
    let globals: std::collections::BTreeSet<String> = files
        .iter()
        .filter(|p| ext_of(p) == "luau")
        .flat_map(|p| script::luau_globals(&read(p)))
        .collect();
    // Os comandos do ViewModel de um `.gv`, embutido ou no `.vm.luau` ao lado.
    let commands_of = |path: &String, text: &str| match script::gv_viewmodel_inline(text) {
        Some(corpo) => script::vm_commands(&corpo),
        None => script::gv_viewmodel(text)
            .map(|src| {
                let dir = Path::new(path.as_str()).parent().unwrap_or(Path::new(""));
                script::vm_commands(&read(&dir.join(src).to_string_lossy().into_owned()))
            })
            .unwrap_or_default(),
    };
    // Um `component(scope = parent)` chama comandos do ViewModel de quem o usa:
    // vale qualquer comando de qualquer `.gv`.
    let from_parents: std::collections::BTreeSet<String> = files
        .iter()
        .filter(|p| ext_of(p) == "gv")
        .flat_map(|p| commands_of(p, &read(p)))
        .collect();
    // (arquivo, handler): o mesmo handler em dois `.gv` conta duas vezes.
    let mut missing: Vec<String> = Vec::new();
    for path in files.iter().filter(|p| ext_of(p) == "gv" && area_of(p).is_some()) {
        let text = read(path);
        let commands = commands_of(path, &text);
        for handler in script::gv_handlers(&text).0 {
            let inherited = text.contains("component(scope = parent)")
                && from_parents.contains(&handler);
            if !inherited && !globals.contains(&handler) && !commands.contains(&handler) {
                missing.push(format!("`{handler}` ({})", split_dir(path).1));
            }
        }
    }
    if missing.is_empty() {
        return;
    }
    if missing.len() <= MAX_HANDLERS_SEM_FUNCAO {
        eprintln!(
            "indexer: aviso: handler sem função Luau (bug do app? veja o `glacier check`): {}",
            missing.join(", ")
        );
        return;
    }
    let n = missing.len();
    missing.truncate(6);
    errors.push(format!(
        "{n} handlers dos `.gv` sem função Luau com o nome (o normal é zero): o extrator \
         (GVB_HANDLER/ACOES_DO_MOTOR em script.rs) está lendo errado? ex.: {}",
        missing.join(", ")
    ));
}

/// Raiz do **agregador** (onde moram `docs/` e os submodules): o toplevel git de
/// onde o indexador roda. Sem `.gitmodules` aqui, não é o agregador.
fn repo_root() -> Result<PathBuf, String> {
    let out = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|e| format!("git não rodou: {e}"))?;
    if !out.status.success() {
        return Err("não é um repositório git".into());
    }
    let root = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
    if !root.join(".gitmodules").is_file() {
        return Err(format!(
            "{} não é o agregador (sem .gitmodules): rode a partir da raiz do rustploy, \
             clonado com --recurse-submodules",
            root.display()
        ));
    }
    Ok(root)
}

/// Diretórios dos submodules, lidos do `.gitmodules` do agregador.
fn submodule_dirs(root: &Path) -> Vec<String> {
    let Ok(out) = Command::new("git")
        .current_dir(root)
        .args(["config", "-f", ".gitmodules", "--get-regexp", r"^submodule\..*\.path$"])
        .output()
    else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.split_whitespace().nth(1).map(str::to_owned))
        .collect()
}

/// `git ls-files` (versionados + novos não ignorados) de um repo, com `prefix/`.
fn ls_files(dir: &Path, prefix: &str) -> Result<Vec<String>, String> {
    let out = Command::new("git")
        .current_dir(dir)
        .args(["ls-files", "--cached", "--others", "--exclude-standard"])
        .output()
        .map_err(|e| format!("git ls-files não rodou: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git ls-files falhou em {}: {}",
            dir.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|p| dir.join(p).is_file())
        .map(|p| format!("{prefix}{p}"))
        .collect())
}

/// Arquivos do agregador **e** dos submodules (com o diretório do submodule como
/// prefixo), para indexar antes do commit. Um submodule não clonado é erro: o
/// índice dele sumiria em silêncio.
fn tracked_files(root: &Path) -> Result<Vec<String>, String> {
    let subs = submodule_dirs(root);
    let mut files = ls_files(root, "")?;
    // Os gitlinks aparecem no ls-files do agregador como "arquivo" do submodule.
    files.retain(|p| !subs.iter().any(|s| p == s));
    for sub in &subs {
        let dir = root.join(sub);
        if !dir.join(".git").exists() {
            return Err(format!(
                "submodule `{sub}` não está clonado (git submodule update --init)"
            ));
        }
        files.extend(ls_files(&dir, &format!("{sub}/"))?);
    }
    files.sort();
    files.dedup();
    Ok(files)
}

fn ext_of(path: &str) -> &str {
    path.rsplit_once('.').map(|(_, e)| e).unwrap_or("")
}

/// Arquivos cujos símbolos entram nos índices de área.
fn is_indexed(path: &str) -> bool {
    let ext = ext_of(path);
    ext == "rs" || script::EXTENSIONS.contains(&ext)
}

fn area_of(path: &str) -> Option<usize> {
    // Cópia da `rustploy-ui`: o original já é a área `ui.md`.
    if path.starts_with("rustploy-gui/.glacier/") {
        return None;
    }
    AREAS
        .iter()
        .position(|(_, _, prefixes)| prefixes.iter().any(|p| path.starts_with(p)))
}

fn split_dir(path: &str) -> (&str, &str) {
    match path.rfind('/') {
        Some(i) => (&path[..=i], &path[i + 1..]),
        None => ("", path),
    }
}

// ── INDEX.md ─────────────────────────────────────────────────────────────────

fn render_index(root: &Path, files: &[String]) -> String {
    let mut s = String::new();
    s.push_str("# Índice do repositório\n\n");
    s.push_str(
        "> Gerado por `make index`; não editar à mão. Sem números de linha:\n\
         > ache o arquivo aqui, o símbolo no índice da área e a linha com\n\
         > `grep -n \"fn nome\" <arquivo>`. Leia só o trecho, nunca o arquivo grande inteiro.\n\n",
    );
    s.push_str("## Índices de símbolos por área\n\n");
    for (file, title, prefixes) in AREAS {
        let _ = writeln!(s, "- `{file}` — {title} ({})", prefixes.join(", "));
    }
    let _ = writeln!(
        s,
        "- `{COMMANDS_MD}` — cada `Command`: handler no daemon + quem chama na GUI e na webui, e a paridade"
    );
    render_external_docs(root, &mut s);
    s.push_str("\n## Árvore\n");

    let mut dirs: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut binaries: BTreeMap<&str, usize> = BTreeMap::new();
    let mut collapsed: BTreeMap<&str, usize> = BTreeMap::new();
    for path in files {
        // O próprio índice já está listado em "Índices de símbolos por área".
        if path.starts_with(OUT_DIR) {
            continue;
        }
        if let Some((prefix, _)) = COLLAPSE.iter().find(|(p, _)| path.starts_with(p)) {
            *collapsed.entry(prefix).or_default() += 1;
            continue;
        }
        let (dir, name) = split_dir(path);
        let ext = name.rsplit('.').next().unwrap_or("");
        if BINARY_EXT.contains(&ext) {
            *binaries.entry(dir).or_default() += 1;
            continue;
        }
        dirs.entry(dir).or_default().push(name);
    }
    // Garante que o diretório-pai de um colapsado e os que só têm imagens
    // apareçam na árvore, mesmo sem nenhum arquivo listável.
    for prefix in collapsed.keys() {
        dirs.entry(split_dir(prefix.trim_end_matches('/')).0)
            .or_default();
    }

    for (dir, names) in &dirs {
        let label = if dir.is_empty() { "(raiz)" } else { dir };
        let _ = write!(s, "\n### {label}");
        let area = names
            .iter()
            .map(|n| format!("{dir}{n}"))
            .filter(|p| is_indexed(p))
            .find_map(|p| area_of(&p));
        if let Some(i) = area {
            let _ = write!(s, " → {}", AREAS[i].0);
        }
        s.push('\n');
        if let Some((_, desc)) = NAMES_ONLY.iter().find(|(p, _)| p == dir) {
            let stems: Vec<&str> = names.iter().map(|n| n.trim_end_matches(".rs")).collect();
            let _ = writeln!(
                s,
                "- {} arquivos, {desc}: {}",
                names.len(),
                stems.join(", ")
            );
            continue;
        }
        for name in names {
            let path = format!("{dir}{name}");
            match describe_file(root, &path) {
                Some(d) => {
                    let _ = writeln!(s, "- {name} — {}", short(&d, 100));
                }
                None => {
                    let _ = writeln!(s, "- {name}");
                }
            }
        }
        for (prefix, desc) in COLLAPSE {
            if split_dir(prefix.trim_end_matches('/')).0 == *dir {
                let n = collapsed.get(prefix).copied().unwrap_or(0);
                let sub = split_dir(prefix.trim_end_matches('/')).1;
                let _ = writeln!(s, "- {sub}/ — {desc} ({n} arquivos, não indexados)");
            }
        }
        if let Some(n) = binaries.get(dir) {
            let _ = writeln!(s, "- (+{n} imagens/fontes)");
        }
    }
    s
}

/// Seção com a doc das dependências que não moram no repo (ver `EXTERNAL_DOCS`).
fn render_external_docs(root: &Path, s: &mut String) {
    s.push_str("\n## Documentação de dependências (fora do repo)\n");
    for (krate, manifest, docs) in EXTERNAL_DOCS {
        let version = fs::read_to_string(root.join(manifest))
            .ok()
            .and_then(|text| pinned_version(&text, krate));
        let Some(version) = version else {
            let _ = writeln!(s, "\n- `{krate}`: versão não achada em `{manifest}`");
            continue;
        };
        let _ = writeln!(
            s,
            "\n`{krate}` {version} (fixada em `{manifest}`), em \
             `~/.cargo/registry/src/*/{krate}-{version}/`:"
        );
        for (file, what) in *docs {
            let _ = writeln!(s, "- {file} — {what}");
        }
    }
}

/// `nome = "1.2"` ou `nome = { version = "1.2", … }` num `Cargo.toml`.
fn pinned_version(manifest: &str, krate: &str) -> Option<String> {
    let line = manifest
        .lines()
        .find(|l| l.trim_start().starts_with(&format!("{krate} ")) || l.trim_start().starts_with(&format!("{krate}=")))?;
    let value = line.split_once('=')?.1;
    let value = match value.find("version") {
        Some(i) => &value[i..],
        None => value,
    };
    let start = value.find('"')? + 1;
    let len = value[start..].find('"')?;
    Some(value[start..start + len].trim_start_matches(['=', '^', '~']).to_owned())
}

/// Uma linha de descrição por arquivo, só de fontes baratas e confiáveis.
fn describe_file(root: &Path, path: &str) -> Option<String> {
    let text = fs::read_to_string(root.join(path)).ok()?;
    if path.ends_with(".rs") {
        let file = syn::parse_file(&text).ok()?;
        doc_summary(&file.attrs)
    } else if script::EXTENSIONS.contains(&ext_of(path)) {
        script::describe(path, &text)
    } else if path.ends_with(".md") {
        let line = text.lines().find(|l| l.starts_with("# "))?;
        Some(line[2..].trim().to_owned())
    } else if path.ends_with("Cargo.toml") {
        let line = text.lines().find(|l| l.starts_with("description"))?;
        Some(line.split_once('=')?.1.trim().trim_matches('"').to_owned())
    } else {
        None
    }
}

// ── Áreas ────────────────────────────────────────────────────────────────────

const RUST_NOTATION: &str = "> Rust: métodos indentados sob `impl Tipo`; `struct`/`enum` listam campos/variantes;\n\
     > `impl A, B for T` = impls de traits comuns (métodos omitidos).\n";

/// Um arquivo que não dá para ler ou parsear vai para `errors` (e o índice
/// não é gravado), em vez de virar uma entrada quebrada no meio do índice.
fn render_area(root: &Path, title: &str, paths: &[&String], errors: &mut Vec<String>) -> String {
    // Por diretório e depois por nome: ordenar pela string do caminho põe
    // `components/x` no meio dos arquivos do diretório pai e repete o cabeçalho.
    let mut paths = paths.to_vec();
    paths.sort_by(|a, b| split_dir(a).cmp(&split_dir(b)));
    let mut s = String::new();
    let _ = writeln!(s, "# Índice: {title}\n");
    s.push_str(
        "> Gerado por `make index`; não editar à mão. Sem números de linha:\n\
         > `grep -n \"nome\" <dir><arquivo>` dá a linha. Cada item: `nome(params) — doc`.\n",
    );
    let mut exts: Vec<&str> = paths.iter().map(|p| ext_of(p)).collect();
    exts.sort();
    exts.dedup();
    for ext in exts {
        let note = if ext == "rs" {
            Some(RUST_NOTATION)
        } else {
            script::notation(ext)
        };
        s.push_str(note.unwrap_or(""));
    }
    let mut last_dir = "";
    for path in paths {
        let (dir, name) = split_dir(path);
        if dir != last_dir {
            let _ = writeln!(s, "\n## {dir}");
            last_dir = dir;
        }
        let text = match fs::read_to_string(root.join(path)) {
            Ok(t) => t,
            Err(e) => {
                errors.push(format!("{path}: {e}"));
                continue;
            }
        };
        if ext_of(path) != "rs" {
            match script::describe(path, &text) {
                Some(d) => {
                    let _ = writeln!(s, "\n### {name} — {d}");
                }
                None => {
                    let _ = writeln!(s, "\n### {name}");
                }
            }
            s.push_str(&script::render(path, &text));
            continue;
        }
        match syn::parse_file(&text) {
            Ok(file) => {
                let mut r = Renderer::default();
                r.items(&file.items, "");
                match doc_summary(&file.attrs) {
                    Some(d) => {
                        let _ = writeln!(s, "\n### {name} — {d}");
                    }
                    None => {
                        let _ = writeln!(s, "\n### {name}");
                    }
                }
                s.push_str(&r.out);
                // Num arquivo de testes os nomes são o conteúdo (e dizem onde
                // testar uma tela); no meio de código, só a contagem.
                if is_test_file(path) && !r.tests.is_empty() {
                    let _ = writeln!(s, "testes: {}", r.tests.join(", "));
                } else if !r.tests.is_empty() {
                    let _ = writeln!(s, "({} testes)", r.tests.len());
                }
            }
            Err(e) => errors.push(format!("{path}: não parseou: {e}")),
        }
    }
    s
}

#[derive(Default)]
struct Renderer {
    out: String,
    /// Nomes das funções de teste, na ordem do arquivo.
    tests: Vec<String>,
}

/// `foo_tests.rs`, `foo_test.rs`, `tests.rs` ou qualquer `.rs` sob `tests/`.
fn is_test_file(path: &str) -> bool {
    let name = split_dir(path).1.trim_end_matches(".rs");
    name == "tests" || name.ends_with("_tests") || name.ends_with("_test") || path.contains("/tests/")
}

impl Renderer {
    fn line(&mut self, indent: &str, body: String, attrs: &[syn::Attribute]) {
        match doc_summary(attrs) {
            Some(d) => {
                let _ = writeln!(self.out, "{indent}{body} — {d}");
            }
            None => {
                let _ = writeln!(self.out, "{indent}{body}");
            }
        }
    }

    fn items(&mut self, items: &[syn::Item], indent: &str) {
        // impls de traits comuns agrupados por tipo, emitidos no fim.
        let mut common: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut consts: Vec<String> = Vec::new();

        for item in items {
            use syn::Item::*;
            match item {
                Fn(f) => {
                    if is_test(&f.attrs) {
                        self.tests.push(f.sig.ident.to_string());
                    } else {
                        self.line(indent, format!("fn {}", signature(&f.sig)), &f.attrs);
                    }
                }
                Struct(st) => {
                    let body = match &st.fields {
                        syn::Fields::Named(n) => {
                            let names: Vec<String> = n
                                .named
                                .iter()
                                .filter_map(|f| f.ident.as_ref().map(|i| i.to_string()))
                                .collect();
                            format!("struct {} {{ {} }}", st.ident, names.join(", "))
                        }
                        syn::Fields::Unnamed(u) => {
                            let tys: Vec<String> =
                                u.unnamed.iter().map(|f| tokens(&f.ty)).collect();
                            format!("struct {}({})", st.ident, tys.join(", "))
                        }
                        syn::Fields::Unit => format!("struct {}", st.ident),
                    };
                    self.line(indent, body, &st.attrs);
                }
                Enum(en) => {
                    let names: Vec<String> =
                        en.variants.iter().map(|v| v.ident.to_string()).collect();
                    self.line(
                        indent,
                        format!("enum {} {{ {} }}", en.ident, names.join(", ")),
                        &en.attrs,
                    );
                }
                Union(u) => self.line(indent, format!("union {}", u.ident), &u.attrs),
                Trait(t) => {
                    self.line(indent, format!("trait {}", t.ident), &t.attrs);
                    let inner = format!("{indent}  ");
                    for ti in &t.items {
                        if let syn::TraitItem::Fn(f) = ti {
                            self.line(&inner, format!("fn {}", signature(&f.sig)), &f.attrs);
                        }
                    }
                }
                Type(t) => self.line(
                    indent,
                    format!("type {} = {}", t.ident, short(&tokens(&t.ty), 50)),
                    &t.attrs,
                ),
                Const(c) => self.const_like(indent, c.ident.to_string(), &c.attrs, &mut consts),
                Static(c) => self.const_like(indent, c.ident.to_string(), &c.attrs, &mut consts),
                Macro(m) => {
                    if let Some(id) = &m.ident {
                        self.line(indent, format!("macro_rules! {id}"), &m.attrs);
                    }
                }
                Mod(m) => {
                    if is_cfg_test(&m.attrs) {
                        if let Some((_, inner)) = &m.content {
                            collect_tests(inner, &mut self.tests);
                        }
                    } else if let Some((_, inner)) = &m.content {
                        self.line(indent, format!("mod {}", m.ident), &m.attrs);
                        self.items(inner, &format!("{indent}  "));
                    }
                }
                Impl(im) => self.impl_block(im, indent, &mut common),
                _ => {}
            }
        }
        if !consts.is_empty() {
            let _ = writeln!(self.out, "{indent}const {}", consts.join(", "));
        }
        for (ty, traits) in common {
            let _ = writeln!(self.out, "{indent}impl {} for {ty}", traits.join(", "));
        }
    }

    /// Constantes documentadas ganham linha própria; as outras viram uma lista.
    fn const_like(
        &mut self,
        indent: &str,
        name: String,
        attrs: &[syn::Attribute],
        rest: &mut Vec<String>,
    ) {
        if doc_summary(attrs).is_some() {
            self.line(indent, format!("const {name}"), attrs);
        } else {
            rest.push(name);
        }
    }

    fn impl_block(
        &mut self,
        im: &syn::ItemImpl,
        indent: &str,
        common: &mut BTreeMap<String, Vec<String>>,
    ) {
        let ty = tokens(&im.self_ty);
        let fns: Vec<&syn::ImplItemFn> = im
            .items
            .iter()
            .filter_map(|i| {
                if let syn::ImplItem::Fn(f) = i {
                    Some(f)
                } else {
                    None
                }
            })
            .collect();

        let Some((_, trait_path, _)) = &im.trait_ else {
            self.line(indent, format!("impl {ty}"), &im.attrs);
            let inner = format!("{indent}  ");
            for f in fns {
                if is_test(&f.attrs) {
                    self.tests.push(f.sig.ident.to_string());
                } else {
                    self.line(&inner, format!("fn {}", signature(&f.sig)), &f.attrs);
                }
            }
            return;
        };

        let trait_name = trait_path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default();
        let trait_str = tokens(trait_path);
        if COMMON_TRAITS.contains(&trait_name.as_str()) {
            common.entry(ty).or_default().push(trait_str);
        } else {
            // Trait do projeto: os nomes dos métodos ajudam a achar a
            // implementação concreta; a doc de cada um mora na trait.
            let names: Vec<String> = fns.iter().map(|f| f.sig.ident.to_string()).collect();
            self.line(
                indent,
                format!("impl {trait_str} for {ty}: {}", names.join(", ")),
                &im.attrs,
            );
        }
    }
}

fn collect_tests(items: &[syn::Item], out: &mut Vec<String>) {
    for item in items {
        match item {
            syn::Item::Fn(f) if is_test(&f.attrs) => out.push(f.sig.ident.to_string()),
            syn::Item::Mod(m) => {
                if let Some((_, inner)) = &m.content {
                    collect_tests(inner, out);
                }
            }
            _ => {}
        }
    }
}

/// `#[test]`, `#[tokio::test]` e afins.
fn is_test(attrs: &[syn::Attribute]) -> bool {
    attrs
        .iter()
        .any(|a| a.path().segments.last().is_some_and(|s| s.ident == "test"))
}

fn is_cfg_test(attrs: &[syn::Attribute]) -> bool {
    attrs
        .iter()
        .any(|a| a.path().is_ident("cfg") && tokens(&a.meta).contains("test"))
}

/// `nome(a, b) -> Ret`: só os nomes dos parâmetros (os tipos custam caro e
/// raramente ajudam a achar) e o retorno só quando é curto o bastante.
fn signature(sig: &syn::Signature) -> String {
    let params: Vec<String> = sig
        .inputs
        .iter()
        .filter_map(|arg| match arg {
            syn::FnArg::Receiver(_) => None,
            syn::FnArg::Typed(pt) => Some(match &*pt.pat {
                syn::Pat::Ident(pi) => pi.ident.to_string(),
                other => tokens(other),
            }),
        })
        .collect();
    let mut s = format!("{}({})", sig.ident, params.join(", "));
    if let syn::ReturnType::Type(_, ty) = &sig.output {
        let ret = tokens(ty);
        if ret.len() <= 40 {
            let _ = write!(s, " -> {ret}");
        }
    }
    s
}

/// Tokens → texto compacto (`Result < Vec < T > >` → `Result<Vec<T>>`).
fn tokens<T: ToTokens>(t: &T) -> String {
    let mut s = t.to_token_stream().to_string();
    for (from, to) in [
        (" < ", "<"),
        ("< ", "<"),
        (" <", "<"),
        (" >", ">"),
        (" :: ", "::"),
        (":: ", "::"),
        ("& ", "&"),
        (" ,", ","),
        ("' ", "'"),
        ("( ", "("),
        (" )", ")"),
        ("[ ", "["),
        (" ]", "]"),
    ] {
        s = s.replace(from, to);
    }
    s
}

fn short(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_owned()
    } else {
        // Corta na última palavra inteira ("on_click/on_submit…", não
        // "on_click/on_sub…"), salvo se isso jogaria fora mais da metade.
        let cut: String = s.chars().take(max).collect();
        let cut = match cut.rfind(' ') {
            Some(i) if i >= cut.len() / 2 => &cut[..i],
            _ => &cut[..],
        };
        format!("{}…", cut.trim_end_matches([',', ';', ':', ' ', '(', '—']))
    }
}

/// Primeira frase da doc (`///` ou `//!`), limitada, numa linha só.
fn doc_summary(attrs: &[syn::Attribute]) -> Option<String> {
    let mut lines = Vec::new();
    for a in attrs {
        let syn::Meta::NameValue(nv) = &a.meta else {
            continue;
        };
        if !nv.path.is_ident("doc") {
            continue;
        }
        if let syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(s),
            ..
        }) = &nv.value
        {
            lines.push(s.value());
        }
    }
    summarize(lines.iter().map(String::as_str))
}

/// Primeira frase do primeiro parágrafo de um comentário, limitada, numa
/// linha só. Um título markdown (`# X`) vale como resumo.
fn summarize<'a>(lines: impl Iterator<Item = &'a str>) -> Option<String> {
    let mut para = String::new();
    for l in lines.map(str::trim) {
        if l.is_empty() {
            if para.is_empty() {
                continue;
            }
            break;
        }
        let l = l.trim_start_matches('#').trim();
        // Linha quebrada em "round-" / "a/" continua a mesma palavra.
        if !para.is_empty() && !para.ends_with(['-', '/']) {
            para.push(' ');
        }
        para.push_str(l);
    }
    if para.is_empty() {
        return None;
    }
    // Fim da frase = ". " que não fecha um item numerado ("1. ", "2. ").
    let end = para.match_indices(". ").map(|(i, _)| i).find(|&i| {
        let before = para[..i].trim_end_matches(|c: char| c.is_ascii_digit());
        before.len() == i || !(before.is_empty() || before.ends_with(char::is_whitespace))
    });
    let sentence = match end {
        Some(i) => &para[..=i],
        None => &para,
    };
    Some(short(sentence.trim(), 100))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_corta_na_palavra() {
        assert_eq!(short("curto", 10), "curto");
        assert_eq!(
            short("handlers de on_click/on_submit ganham a trava", 30),
            "handlers de on_click/on_submit…"
        );
        // Pontuação solta no fim do corte não fica pendurada antes do "…".
        assert_eq!(short("um, dois, três, quatro", 9), "um, dois…");
        // Sem espaço na metade final: corta seco em vez de perder quase tudo.
        assert_eq!(short("a palavrasemespacoalgum", 12), "a palavrasem…");
    }

    #[test]
    fn pinned_version_nas_duas_formas() {
        let toml = r#"
[dependencies]
glacier-ui = { version = "0.171.1", features = ["tray"] }
glacier-ui-extra = "9.9"
serde = "^1.0.200"
"#;
        assert_eq!(pinned_version(toml, "glacier-ui").as_deref(), Some("0.171.1"));
        assert_eq!(pinned_version(toml, "serde").as_deref(), Some("1.0.200"));
        // Prefixo igual não confunde uma crate com outra.
        assert_eq!(pinned_version(toml, "glacier-ui-extra").as_deref(), Some("9.9"));
        assert_eq!(pinned_version(toml, "tokio"), None);
    }

    #[test]
    fn arquivos_de_teste() {
        assert!(is_test_file("rustploy-daemon/crates/daemon/src/api/web_ui/headless_tests.rs"));
        assert!(is_test_file("a/b/tests.rs"));
        assert!(is_test_file("a/b/foo_test.rs"));
        assert!(is_test_file("rustploy-gui/tests/templates_render.rs"));
        assert!(!is_test_file("rustploy-daemon/crates/daemon/src/store/services.rs"));
        assert!(!is_test_file("a/b/contests_helper.rs"));
    }

    #[test]
    fn testes_viram_lista_de_nomes() {
        let file = syn::parse_file(
            "fn ajuda() {}\n#[test]\nfn um() {}\n#[tokio::test]\nasync fn dois() {}\n\
             #[cfg(test)]\nmod tests { #[test] fn tres() {} }\n",
        )
        .unwrap();
        let mut r = Renderer::default();
        r.items(&file.items, "");
        assert_eq!(r.tests, ["um", "dois", "tres"]);
        assert!(r.out.contains("fn ajuda()"), "{}", r.out);
        assert!(!r.out.contains("um("), "{}", r.out);
    }

    /// Diretório temporário com a estrutura que `area_of` espera.
    fn repo_falso(nome: &str, arquivos: &[(&str, &str)]) -> (PathBuf, Vec<String>) {
        let root = std::env::temp_dir().join(format!("indexer-teste-{nome}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let mut paths = Vec::new();
        for (path, text) in arquivos {
            let full = root.join(path);
            fs::create_dir_all(full.parent().unwrap()).unwrap();
            fs::write(full, text).unwrap();
            paths.push(path.to_string());
        }
        (root, paths)
    }

    fn gvs(n: usize, conteudo: &str) -> Vec<(String, String)> {
        (0..n)
            .map(|i| (format!("rustploy-gui/views/tela_{i}.component.gv"), conteudo.to_owned()))
            .collect()
    }

    #[test]
    fn check_parsers_reprova_formato_irreconhecivel() {
        let velhos = gvs(12, "<component>\n  <prop name=\"x\"/>\n</component>\n");
        let refs: Vec<(&str, &str)> = velhos.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let (root, files) = repo_falso("velho", &refs);
        let mut errors = Vec::new();
        check_parsers(&root, &files, &mut errors);
    check_handlers(&root, &files, &mut errors);
        let _ = fs::remove_dir_all(&root);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("12 de 12 arquivos `.gv`"), "{errors:?}");
    }

    #[test]
    fn check_parsers_aceita_o_formato_atual_e_poucos_vazios() {
        let mut atuais = gvs(12, "// Uma tela.\ncomponent {\n  prop(name = x)\n}\n");
        // Uns poucos sem nada (ex.: um .gv só de layout) não reprovam.
        atuais.push(("rustploy-gui/views/vazio_a.component.gv".into(), "component {}\n".into()));
        atuais.push(("rustploy-gui/views/vazio_b.component.gv".into(), "component {}\n".into()));
        let refs: Vec<(&str, &str)> = atuais.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let (root, files) = repo_falso("atual", &refs);
        let mut errors = Vec::new();
        check_parsers(&root, &files, &mut errors);
    check_handlers(&root, &files, &mut errors);
        let _ = fs::remove_dir_all(&root);
        assert!(errors.is_empty(), "{errors:?}");
    }

    fn tela_com_handlers(i: usize, handlers: &[&str]) -> (String, String) {
        let botoes: String = handlers
            .iter()
            .map(|h| format!("  button(on_click = {h}(@id))\n"))
            .collect();
        (
            format!("rustploy-gui/views/tela_{i}.component.gv"),
            format!("// Tela {i}.\ncomponent {{\n{botoes}}}\n"),
        )
    }

    #[test]
    fn check_handlers_aceita_quando_os_handlers_existem() {
        let mut arquivos: Vec<(String, String)> =
            (0..10).map(|i| tela_com_handlers(i, &["salvar", "abrir"])).collect();
        // Um handler sem função (bug do app, não do índice) não reprova.
        arquivos.push(tela_com_handlers(10, &["esquecido"]));
        arquivos.push((
            "rustploy-gui/views/scripts/handlers/a.luau".into(),
            "-- Handlers.\nfunction salvar(id)\nend\nabrir = function(id)\nend\nlocal function privada()\nend\n".into(),
        ));
        let refs: Vec<(&str, &str)> = arquivos.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let (root, files) = repo_falso("handlers-ok", &refs);
        let mut errors = Vec::new();
        check_handlers(&root, &files, &mut errors);
        let _ = fs::remove_dir_all(&root);
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn check_handlers_reprova_extrator_lendo_errado() {
        // Simula o extrator devolvendo nomes que não são funções: a maioria
        // dos handlers não acha função Luau.
        let mut arquivos: Vec<(String, String)> =
            (0..10).map(|i| tela_com_handlers(i, &["salvar", "inexistente"])).collect();
        arquivos.push((
            "rustploy-gui/views/scripts/a.luau".into(),
            "function salvar()\nend\nfunction M.inexistente()\nend\n".into(),
        ));
        let refs: Vec<(&str, &str)> = arquivos.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let (root, files) = repo_falso("handlers-errado", &refs);
        let mut errors = Vec::new();
        check_handlers(&root, &files, &mut errors);
        let _ = fs::remove_dir_all(&root);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("`inexistente`"), "{errors:?}");
    }

    #[test]
    fn check_handlers_tres_sem_funcao_ja_reprovam() {
        // O caso do `:action = t(…)`: poucos nomes falsos, mas mais que o
        // ruído normal de zero.
        let mut arquivos: Vec<(String, String)> =
            (0..3).map(|i| tela_com_handlers(i, &["salvar", "t"])).collect();
        arquivos.push(("rustploy-gui/views/scripts/a.luau".into(), "function salvar()\nend\n".into()));
        let refs: Vec<(&str, &str)> = arquivos.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let (root, files) = repo_falso("handlers-tres", &refs);
        let mut errors = Vec::new();
        check_handlers(&root, &files, &mut errors);
        let _ = fs::remove_dir_all(&root);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].starts_with("3 handlers"), "{errors:?}");
    }

    #[test]
    fn check_parsers_ignora_amostra_pequena() {
        // Menos de 10 arquivos: pouco para concluir que o formato mudou.
        let velhos = gvs(5, "<component/>\n");
        let refs: Vec<(&str, &str)> = velhos.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let (root, files) = repo_falso("pequeno", &refs);
        let mut errors = Vec::new();
        check_parsers(&root, &files, &mut errors);
    check_handlers(&root, &files, &mut errors);
        let _ = fs::remove_dir_all(&root);
        assert!(errors.is_empty(), "{errors:?}");
    }
}
