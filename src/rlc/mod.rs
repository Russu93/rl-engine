//! `rlc` — компилятор рогаликов.
//!
//! Поддерживаемые подкоманды:
//!   * `rlc build <game.rgl> [-o OUT]`  — упаковать ресурсы и скомпилировать
//!     нативный бинарник;
//!   * `rlc pack  <game.rgl> -o OUT.rlpack` — только собрать бинарный архив
//!     ресурсов (без компиляции);
//!   * `rlc run   <game.rgl>` — разобрать, упаковать и сразу запустить игру
//!     в терминале (без создания бинарника);
//!   * `rlc check <game.rgl>` — проверить синтаксис `.rgl`-файла;
//!   * `rlc new <имя> [папка]` — создать скелет нового проекта (`.rgl` +
//!     Lua-скрипт + README).

pub mod parser;
pub mod codegen;
pub mod build;
pub mod scaffold;

use std::path::{Path, PathBuf};

/// Точка входа, которую вызывает бинарник `rlc` (см. `src/bin/rlc.rs`).
///
/// Печатает ошибку и завершает процесс с кодом 1, если команда завершилась
/// с ошибкой.
pub fn cli_main() {
    // Собираем аргументы без имени программы (args[0]).
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = run(args) {
        eprintln!("rlc: error: {}", e);
        std::process::exit(1);
    }
}

/// Разбирает аргументы и вызывает соответствующую подкоманду.
fn run(args: Vec<String>) -> Result<(), String> {
    // Без аргументов показываем справку.
    let Some(cmd) = args.first() else {
        print_help();
        return Ok(());
    };
    match cmd.as_str() {
        "-h" | "--help" | "help" => {
            print_help();
            Ok(())
        }
        "build" => cmd_build(&args[1..]),
        "pack" => cmd_pack(&args[1..]),
        "run" => cmd_run(&args[1..]),
        "check" => cmd_check(&args[1..]),
        "new" => cmd_new(&args[1..]),
        other => Err(format!("unknown command '{}'. Try `rlc help`.", other)),
    }
}

/// Печатает краткую справку по всем подкомандам.
fn print_help() {
    println!(
        r#"rlc {ver} — roguelike compiler

USAGE:
    rlc build <game.rgl> [-o OUTPUT]   Pack assets and compile a native binary
    rlc pack  <game.rgl> -o OUT.rlpack Assemble the binary asset pack only
    rlc run   <game.rgl>               Parse, pack and play in-terminal
    rlc check <game.rgl>               Validate a .rgl file
    rlc new   <name> [DIR] [--template T]  Scaffold a new project (rgl + lua)
    rlc help                           Show this help

OPTIONS:
    -o, --output <PATH>   Output path (binary for `build`, .rlpack for `pack`)
    -t, --template <T>    Project template for `new`:
                          basic — room with gold and goblin (victory collect)
                          arena — arena with enemy waves (victory kill)
                          dark  — dark cave: key, locked door, inferno theme
"#,
        ver = env!("CARGO_PKG_VERSION")
    );
}

/// Читает исходник `.rgl` из файла по пути `path`.
fn read_source(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("cannot read '{}': {}", path, e))
}

/// Разбирает `.rgl`-файл в [`GameDef`] и выполняет базовые проверки.
///
/// Пока что единственная проверка: у каждой сущности индекс тайла должен
/// существовать в массиве тайлов.
fn parse_file(path: &str) -> Result<crate::game::GameDef, String> {
    let src = read_source(path)?;
    // Базовый каталог — папка, где лежит .rgl: из него разрешаются пути
    // в директиве `script`.
    let base = Path::new(path).parent();
    let def = parser::parse_with_base(&src, base)?;
    // Проверка целостности: тайл каждой сущности должен существовать.
    for e in &def.entities {
        if e.tile as usize >= def.tiles.len() {
            return Err(format!("entity '{}' references missing tile id {}", e.name, e.tile));
        }
    }
    Ok(def)
}

/// Подкоманда `check`: проверяет `.rgl` и печатает сводку.
fn cmd_check(args: &[String]) -> Result<(), String> {
    let path = args
        .first()
        .ok_or("usage: rlc check <game.rgl>")?;
    let def = parse_file(path)?;
    println!(
        "ok: '{}' — {}x{}, {} tiles, {} entities, victory={:?}, script={}",
        def.name,
        def.width,
        def.height,
        def.tiles.len(),
        def.entities.len(),
        def.victory,
        if def.script.is_some() { "lua" } else { "none" }
    );
    Ok(())
}

/// Подкоманда `new`: создаёт скелет нового проекта.
///
/// Формат: `rlc new <name> [DIR] [--template basic|arena|dark]`.
/// Флаги могут стоять в любом порядке; по умолчанию шаблон — `basic`.
fn cmd_new(args: &[String]) -> Result<(), String> {
    let mut positional: Vec<String> = Vec::new();
    let mut template = scaffold::Template::Basic;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--template" || a == "-t" {
            let value = it
                .next()
                .ok_or("usage: rlc new <name> [DIR] [--template basic|arena|dark]")?;
            template = scaffold::parse_template(value)?;
        } else if let Some(value) = a.strip_prefix("--template=") {
            template = scaffold::parse_template(value)?;
        } else {
            positional.push(a.clone());
        }
    }
    let name = positional
        .first()
        .ok_or("usage: rlc new <name> [DIR] [--template basic|arena|dark]")?;
    // Папка проекта: по умолчанию — имя игры в текущем каталоге.
    let dir = positional.get(1).cloned().unwrap_or_else(|| name.clone());
    scaffold::create_with_template(name, &dir, template)
}

/// Подкоманда `pack`: собирает только бинарный архив ресурсов `.rlpack`.
fn cmd_pack(args: &[String]) -> Result<(), String> {
    // Разбираем аргументы: путь к .rgl и необязательный -o OUT.
    let mut path: Option<String> = None;
    let mut out: Option<String> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-o" | "--output" => out = it.next().cloned(),
            s if s.starts_with('-') => return Err(format!("unknown flag '{}'", s)),
            _ => {
                if path.is_none() {
                    path = Some(a.clone());
                }
            }
        }
    }
    let path = path.ok_or("usage: rlc pack <game.rgl> -o OUT.rlpack")?;
    // Если -o не задан, используем имя входного файла с расширением .rlpack.
    let out = out.unwrap_or_else(|| default_pack_path(&path));
    let def = parse_file(&path)?;
    let bytes = crate::pack::pack(&def);
    std::fs::write(&out, &bytes).map_err(|e| format!("cannot write '{}': {}", out, e))?;
    println!("packed {} bytes -> {}", bytes.len(), out);
    Ok(())
}

/// Подкоманда `run`: запускает игру сразу из `.rgl` (без компиляции бинарника).
fn cmd_run(args: &[String]) -> Result<(), String> {
    let path = args.first().ok_or("usage: rlc run <game.rgl>")?;
    let def = parse_file(path)?;
    // Упаковываем и сразу запускаем — так игра проходит тот же путь, что и
    // скомпилированная, но без создания исполняемого файла.
    let bytes = crate::pack::pack(&def);
    crate::game::run_from_pack(&bytes)
}

/// Подкоманда `build`: полный конвейер — упаковка ресурсов + компиляция
/// нативного бинарника.
fn cmd_build(args: &[String]) -> Result<(), String> {
    // Разбираем аргументы: путь к .rgl и необязательный -o OUT.
    let mut path: Option<String> = None;
    let mut out: Option<String> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-o" | "--output" => out = it.next().cloned(),
            s if s.starts_with('-') => return Err(format!("unknown flag '{}'", s)),
            _ => {
                if path.is_none() {
                    path = Some(a.clone());
                }
            }
        }
    }
    let path = path.ok_or("usage: rlc build <game.rgl> [-o OUTPUT]")?;

    // Шаг 0: разбираем игру и вычисляем безопасное имя крейта/бинарника.
    let def = parse_file(&path)?;
    let title = def.name.clone();
    let slug = codegen::slugify(&title);

    // Шаг 1: собираем бинарный архив ресурсов.
    let pack_bytes = crate::pack::pack(&def);

    // Шаг 2: генерируем временный cargo-крейт, вшивающий этот архив.
    // Путь к движку берём из CARGO_MANIFEST_DIR (папка rl-engine).
    let engine_path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let build_root = std::env::temp_dir().join(format!("rlc_build_{}", slug));
    // Начинаем с чистой папки, чтобы артефакты прошлых сборок не протекали.
    let _ = std::fs::remove_dir_all(&build_root);
    codegen::generate_crate(&build_root, &title, &pack_bytes, engine_path)
        .map_err(|e| format!("cannot generate crate: {}", e))?;

    // Шаг 3: компилируем крейт через cargo (release-сборка).
    println!("compiling '{}' ...", title);
    let bin = build::build_release(&build_root, &title)?;

    // Шаг 4: кладём бинарник (и копию .rlpack рядом) в указанное место.
    let out_path = out.unwrap_or_else(|| slug.clone());
    build::copy_binary(&bin, Path::new(&out_path))?;

    // Рядом с бинарником сохраняем копию архива ресурсов — она не нужна для
    // запуска (ресурсы вшиты), но полезна для отладки.
    let pack_out = format!("{}.rlpack", out_path);
    let _ = std::fs::write(&pack_out, &pack_bytes);

    println!("built: {} (assets: {})", out_path, pack_out);
    // Подсказка по запуску: добавляем ./, если путь относительный.
    let run_hint = if out_path.contains('/') {
        out_path.clone()
    } else {
        format!("./{}", out_path)
    };
    println!("run it with: {}", run_hint);
    Ok(())
}

/// Возвращает путь для `.rlpack` по умолчанию: имя входного файла с заменой
/// расширения на `rlpack`.
fn default_pack_path(input: &str) -> String {
    let mut p = PathBuf::from(input);
    p.set_extension("rlpack");
    p.to_string_lossy().into_owned()
}
#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn cmd_new_parses_template_flag() {
        // --template в любом месте аргументов и в форме --template=<T>.
        let dir = std::env::temp_dir().join("rlc_cmd_new_test");
        let _ = std::fs::remove_dir_all(&dir);
        let dir_str = dir.to_str().unwrap().to_string();

        // Флаг после имени: имя и папка — позиционные.
        cmd_new(&args(&["game", &dir_str, "--template", "arena"])).expect("new arena");
        let rgl = std::fs::read_to_string(dir.join("game.rgl")).expect("rgl");
        assert!(rgl.contains("victory kill"), "arena rgl missing");
        let _ = std::fs::remove_dir_all(&dir);

        // --template=<T> в начале.
        cmd_new(&args(&["--template=dark", "game2", &dir_str])).expect("new dark");
        let rgl = std::fs::read_to_string(dir.join("game2.rgl")).expect("rgl");
        assert!(rgl.contains("theme inferno"), "dark rgl missing");
        let _ = std::fs::remove_dir_all(&dir);

        // Неизвестный шаблон — ошибка со списком доступных.
        let err = cmd_new(&args(&["x", &dir_str, "--template", "nope"])).expect_err("bad template");
        assert!(err.contains("unknown template"), "{}", err);
    }

    #[test]
    fn cmd_new_requires_name() {
        // Без имени — понятная ошибка использования.
        let err = cmd_new(&args(&[])).expect_err("no name");
        assert!(err.contains("usage: rlc new"), "{}", err);
    }
}
