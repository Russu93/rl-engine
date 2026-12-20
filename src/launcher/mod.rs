//! `rl-launcher` — основной лаунчер игрового движка rl-engine.
//!
//! Лаунчер — единая точка входа для работы с движком:
//!
//!   * **определяет операционную систему** и проверяет окружение: наличие
//!     Rust-тулчейна (`cargo`/`rustc`) и `git`, собран ли компилятор `rlc`;
//!   * **задаёт вопросы** и узнаёт, куда установить движок и что делать;
//!   * **проверяет репозиторий на новую версию**: сравнивает локальный и
//!     удалённый HEAD;
//!   * **ставит и обновляет** движок и **запускает** игры.
//!
//! Подкоманды:
//!   * `rl-launcher`             — интерактивное меню-лаунчер;
//!   * `rl-launcher check`       — показать ОС и состояние зависимостей;
//!   * `rl-launcher install`     — установить движок (вопрос пути + сборка);
//!   * `rl-launcher update`      — проверить и применить обновления;
//!   * `rl-launcher run <игра>`  — запустить игру (`.rgl` или бинарник).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Резервный URL репозитория движка — используется, если `origin` не найден
/// (например, лаунчер запущен из распакованного архива без `.git`).
const DEFAULT_REPO: &str = "https://gitverse.ru/mrMadNinja/rl-engine.git";

/// Точка входа, которую вызывает бинарник `rl-launcher`
/// (см. `src/bin/rl-launcher.rs`).
///
/// Печатает ошибку и завершает процесс с кодом 1, если команда завершилась
/// с ошибкой.
pub fn cli_main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = run(args) {
        eprintln!("rl-launcher: error: {}", e);
        std::process::exit(1);
    }
}

/// Разбирает аргументы и вызывает соответствующую подкоманду.
fn run(args: Vec<String>) -> Result<(), String> {
    // Без аргументов запускаем интерактивное меню.
    let Some(cmd) = args.first() else {
        return menu();
    };
    match cmd.as_str() {
        "-h" | "--help" | "help" => {
            print_help();
            Ok(())
        }
        "check" => cmd_check(),
        "install" => cmd_install(&args[1..]),
        "update" => cmd_update(),
        "run" => cmd_run(&args[1..]),
        other => Err(format!("unknown command '{}'. Try `rl-launcher help`.", other)),
    }
}

/// Печатает краткую справку по всем подкомандам.
fn print_help() {
    println!(
        r#"rl-launcher {ver} — launcher for the rl-engine game engine

USAGE:
    rl-launcher                 Interactive launcher menu
    rl-launcher check           Detect OS and check dependencies
    rl-launcher install [DIR]   Install the engine into DIR (asks if omitted)
    rl-launcher update          Check the repo for updates and apply them
    rl-launcher run <game>      Run a game (.rgl file or compiled binary)
    rl-launcher help            Show this help

The engine itself is built with `cargo build --release` (needs the Rust
toolchain). `install` compiles it and copies `rlc` into the chosen folder.
"#,
        ver = env!("CARGO_PKG_VERSION")
    );
}

// ---- Определение ОС ----------------------------------------------------------

/// Человекочитаемое имя текущей операционной системы.
pub fn detect_os() -> &'static str {
    let os = std::env::consts::OS;
    match os {
        "macos" => "macOS",
        "linux" => "Linux",
        "windows" => "Windows",
        "android" => "Android",
        "ios" => "iOS",
        "freebsd" => "FreeBSD",
        _ => os,
    }
}

// ---- Проверка зависимостей ---------------------------------------------------

/// Один пункт проверки окружения.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prereq {
    /// Имя инструмента (`cargo`, `rustc`, `git`, `rlc`).
    pub name: &'static str,
    /// Найден ли инструмент.
    pub ok: bool,
    /// Версия или путь (если найден).
    pub version: Option<String>,
    /// Подсказка, что доскачать/установить (если не найден).
    pub hint: &'static str,
}

/// Проверяет окружение: Rust-тулчейн, `git` и наличие собранного `rlc`.
pub fn check_prereqs() -> Vec<Prereq> {
    vec![
        make_prereq("cargo", "установите Rust: https://rustup.rs"),
        make_prereq("rustc", "установите Rust: https://rustup.rs"),
        make_prereq("git", "установите git: https://git-scm.com/downloads"),
        rlc_prereq(),
    ]
}

/// Все ли зависимости на месте.
pub fn prereqs_ok(list: &[Prereq]) -> bool {
    list.iter().all(|p| p.ok)
}

/// Собирает [`Prereq`] для команды, запускающей `--version`.
fn make_prereq(name: &'static str, hint: &'static str) -> Prereq {
    match command_version(name) {
        Some(v) => Prereq { name, ok: true, version: Some(v), hint },
        None => Prereq { name, ok: false, version: None, hint },
    }
}

/// Проверяет наличие собранного `rlc`: рядом с самим лаунчером, в `PATH` или
/// в `target/release` репозитория. Порядок поиска совпадает с [`find_rlc`].
fn rlc_prereq() -> Prereq {
    const HINT: &str = "соберите движок: `rl-launcher install` или `cargo build --release`";
    let exe = engine_bin_name();

    // 1) Рядом с исполняемым файлом лаунчера.
    if let Ok(mut p) = std::env::current_exe() {
        if p.pop() {
            p.push(&exe);
            if p.is_file() {
                return Prereq { name: "rlc", ok: true, version: Some(p.display().to_string()), hint: "" };
            }
        }
    }
    // 2) В PATH.
    if let Some(p) = which(&exe) {
        return Prereq { name: "rlc", ok: true, version: Some(p.display().to_string()), hint: "" };
    }
    // 3) В target/release репозитория движка.
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let candidate = manifest.join("target").join("release").join(&exe);
    if candidate.is_file() {
        return Prereq { name: "rlc", ok: true, version: Some(candidate.display().to_string()), hint: "" };
    }
    Prereq { name: "rlc", ok: false, version: None, hint: HINT }
}

/// Имя исполняемого файла движка с учётом платформы (`rlc` / `rlc.exe`).
fn engine_bin_name() -> String {
    if cfg!(windows) { "rlc.exe".to_string() } else { "rlc".to_string() }
}

/// Возвращает версию инструмента (`--version`), если он доступен в `PATH`.
fn command_version(name: &str) -> Option<String> {
    which(name)?;
    let out = Command::new(name).arg("--version").output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    Some(text.lines().next().unwrap_or("").trim().to_string())
}

/// Ищет исполняемый файл `name` в каталогах из `PATH`.
fn which(name: &str) -> Option<PathBuf> {
    let exe = if cfg!(windows) { format!("{}.exe", name) } else { name.to_string() };
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let cand = dir.join(&exe);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

// ---- Проверка обновлений -----------------------------------------------------

/// Результат проверки обновлений движка.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateStatus {
    /// Локальная версия движка (из `Cargo.toml`).
    pub local_version: String,
    /// Локальный HEAD-коммит (если запускаем из git-репозитория).
    pub local_head: Option<String>,
    /// HEAD-коммит в удалённом репозитории.
    pub remote_head: Option<String>,
    /// Удалённый репозиторий доступен (прошла сетевая проверка).
    pub reachable: bool,
    /// Локальная копия актуальна (или проверить не удалось).
    pub up_to_date: bool,
}

/// Проверяет обновления в репозитории, где лежит лаунчер (или в репозитории
/// движка по умолчанию).
pub fn check_update() -> UpdateStatus {
    check_update_in(None)
}

/// Вариант [`check_update`] с явным каталогом репозитория (`None` — текущий).
pub fn check_update_in(dir: Option<&Path>) -> UpdateStatus {
    let local_version = env!("CARGO_PKG_VERSION").to_string();

    // Определяем корень репозитория и его remote.
    let root = dir.map(|d| d.to_path_buf()).or_else(repo_root_ok);
    let local_head = root.as_deref().and_then(git_head);
    let remote_url = root.as_deref().and_then(git_remote_url).unwrap_or_else(|| DEFAULT_REPO.to_string());
    let remote_head = git_ls_remote_head(&remote_url);

    let reachable = remote_head.is_some();
    let up_to_date = match (&local_head, &remote_head) {
        (Some(l), Some(r)) => l == r,
        // Не удалось сравнить (нет локального git или сети) — не пугаем.
        _ => true,
    };

    UpdateStatus { local_version, local_head, remote_head, reachable, up_to_date }
}

/// `git rev-parse HEAD` в каталоге `dir`.
fn git_head(dir: &Path) -> Option<String> {
    let out = Command::new("git")
        .arg("-C").arg(dir).arg("rev-parse").arg("HEAD")
        .output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// `git remote get-url origin` в каталоге `dir`.
fn git_remote_url(dir: &Path) -> Option<String> {
    let out = Command::new("git")
        .arg("-C").arg(dir).arg("remote").arg("get-url").arg("origin")
        .output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// `git ls-remote <url> HEAD` — хеш удалённой вершины.
fn git_ls_remote_head(url: &str) -> Option<String> {
    let out = Command::new("git")
        .args(["ls-remote", url, "HEAD"])
        .output().ok()?;
    if !out.status.success() {
        return None;
    }
    parse_ls_remote(&out.stdout)
}

/// Разбирает вывод `git ls-remote`: первая колонка — хеш вершины.
///
/// Вынесено в отдельную функцию, чтобы логика парсинга покрылась тестом без
/// сети.
pub fn parse_ls_remote(stdout: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(stdout);
    for line in text.lines() {
        let mut cols = line.split('\t');
        if let (Some(hash), Some(_ref)) = (cols.next(), cols.next()) {
            let hash = hash.trim();
            if !hash.is_empty() {
                return Some(hash.to_string());
            }
        }
    }
    None
}

// ---- Действия ----------------------------------------------------------------

/// Корень git-репозитория рядом с лаунчером (или `None`, если не найден).
fn repo_root_ok() -> Option<PathBuf> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    if manifest.join("Cargo.toml").is_file() && manifest.join(".git").exists() {
        return Some(manifest.to_path_buf());
    }
    None
}

/// Корень репозитория с понятной ошибкой.
fn repo_root() -> Result<PathBuf, String> {
    repo_root_ok().ok_or_else(|| {
        "не найден git-репозиторий rl-engine — запускайте лаунчер из папки проекта".to_string()
    })
}

/// Установка: собирает release-сборку движка и копирует `rlc` в `target_dir`.
fn do_install(target_dir: &Path) -> Result<(), String> {
    let manifest = repo_root()?;
    println!("собираю движок (cargo build --release) ...");
    let status = Command::new("cargo")
        .args(["build", "--release"])
        .current_dir(&manifest)
        .status()
        .map_err(|e| format!("не удалось запустить cargo: {}", e))?;
    if !status.success() {
        return Err("сборка движка завершилась с ошибкой".to_string());
    }

    let exe = engine_bin_name();
    let src = manifest.join("target").join("release").join(&exe);
    if !src.is_file() {
        return Err(format!("после сборки не найден бинарник {}", src.display()));
    }

    std::fs::create_dir_all(target_dir)
        .map_err(|e| format!("не создать папку '{}': {}", target_dir.display(), e))?;
    let dst = target_dir.join(&exe);
    std::fs::copy(&src, &dst)
        .map_err(|e| format!("не скопировать бинарник в '{}': {}", dst.display(), e))?;

    println!("установлено: {}", dst.display());
    Ok(())
}

/// Обновление: `git pull` в репозитории движка.
fn do_update() -> Result<(), String> {
    let root = repo_root()?;
    let status = Command::new("git")
        .arg("pull")
        .current_dir(&root)
        .status()
        .map_err(|e| format!("не удалось запустить git: {}", e))?;
    if !status.success() {
        return Err("git pull завершился с ошибкой".to_string());
    }
    println!("обновлено. Пересоберите движок: `rl-launcher install`.");
    Ok(())
}

/// Запуск игры: `.rgl` прогоняется через `rlc run`, бинарник — напрямую.
fn do_run(game: &str) -> Result<(), String> {
    let path = Path::new(game);
    if path.is_file() && game.ends_with(".rgl") {
        let rlc = find_rlc()?;
        let status = Command::new(rlc)
            .arg("run").arg(game)
            .status()
            .map_err(|e| format!("не удалось запустить rlc: {}", e))?;
        if !status.success() {
            return Err("игра завершилась с ошибкой".to_string());
        }
        Ok(())
    } else if path.is_file() {
        // Готовый бинарник игры.
        let status = Command::new(path)
            .status()
            .map_err(|e| format!("не удалось запустить '{}': {}", game, e))?;
        if !status.success() {
            return Err("игра завершилась с ошибкой".to_string());
        }
        Ok(())
    } else {
        Err(format!("игра не найдена: {}", game))
    }
}

/// Ищет бинарник `rlc` для запуска игр.
fn find_rlc() -> Result<PathBuf, String> {
    find_rlc_impl(None)
}

/// Реализация поиска `rlc` (с явным каталогом для тестов).
///
/// Порядок поиска:
///   1. рядом с исполняемым файлом самого лаунчера (папка, куда его установили);
///   2. в каталогах `PATH`;
///   3. в `target/release` исходного репозитория (запуск из дерева разработки).
///
/// Так «переносной» запуск работает: достаточно положить `rlc.exe` и
/// `rl-launcher.exe` в одну папку.
fn find_rlc_impl(exe_dir: Option<&Path>) -> Result<PathBuf, String> {
    let exe = engine_bin_name();

    // 1) Рядом с самим лаунчером.
    let dir = match exe_dir {
        Some(d) => Some(d.to_path_buf()),
        None => std::env::current_exe().ok().and_then(|mut p| {
            p.pop();
            Some(p)
        }),
    };
    if let Some(d) = dir {
        let cand = d.join(&exe);
        if cand.is_file() {
            return Ok(cand);
        }
    }

    // 2) В PATH.
    if let Some(p) = which(&exe) {
        return Ok(p);
    }

    // 3) В target/release репозитория.
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let candidate = manifest.join("target").join("release").join(&exe);
    if candidate.is_file() {
        return Ok(candidate);
    }

    Err("rlc не найден — выполните `rl-launcher install`".to_string())
}

// ---- Интерактивные вопросы ---------------------------------------------------

/// Печатает приглашение и читает строку из stdin (пусто при EOF/ошибке).
fn read_line(prompt: &str) -> String {
    print!("{}", prompt);
    let _ = std::io::stdout().flush();
    let mut s = String::new();
    match std::io::stdin().read_line(&mut s) {
        Ok(0) | Err(_) => String::new(),
        _ => s.trim().to_string(),
    }
}

/// Вопрос с ответом да/нет; пустой ввод даёт `default`.
fn ask_yn(prompt: &str, default: bool) -> bool {
    let hint = if default { "[Y/n]" } else { "[y/N]" };
    let ans = read_line(&format!("{} {} ", prompt, hint)).to_lowercase();
    match ans.as_str() {
        "" => default,
        "y" | "yes" | "д" | "да" => true,
        "n" | "no" | "н" | "нет" => false,
        _ => default,
    }
}

/// Спрашивает каталог установки; пустой ввод — значение по умолчанию.
fn prompt_install_dir() -> PathBuf {
    let default = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("release");
    let ans = read_line(&format!(
        "Куда установить движок? [{}]: ",
        default.display()
    ));
    if ans.is_empty() {
        default
    } else {
        PathBuf::from(ans)
    }
}

// ---- Подкоманды --------------------------------------------------------------

/// `check`: показывает ОС и состояние зависимостей.
fn cmd_check() -> Result<(), String> {
    println!("ОС: {} ({})", detect_os(), std::env::consts::OS);
    println!();
    let list = check_prereqs();
    for p in &list {
        let mark = if p.ok { "✓" } else { "✗" };
        match &p.version {
            Some(v) => println!("  {} {:<7} {}", mark, p.name, v),
            None => println!("  {} {:<7} не найден — {}", mark, p.name, p.hint),
        }
    }
    println!();
    if prereqs_ok(&list) {
        println!("Всё на месте — движок готов к работе.");
    } else {
        println!("Не хватает зависимостей: доскачайте то, что отмечено ✗.");
    }
    Ok(())
}

/// `install [DIR]`: устанавливает движок в указанный (или спрос) каталог.
fn cmd_install(args: &[String]) -> Result<(), String> {
    let target = match args.first() {
        Some(dir) => PathBuf::from(dir),
        None => prompt_install_dir(),
    };
    if !ask_yn(&format!("Установить движок в {}?", target.display()), true) {
        println!("Отменено.");
        return Ok(());
    }
    do_install(&target)
}

/// `update`: проверяет обновления и (по запросу) применяет их.
fn cmd_update() -> Result<(), String> {
    let status = check_update();
    println!("Локальная версия: {}", status.local_version);
    match (&status.local_head, &status.remote_head) {
        (Some(l), Some(r)) if status.reachable => {
            println!("Локальный HEAD:  {}", short(l));
            println!("Удалённый HEAD:  {}", short(r));
            if status.up_to_date {
                println!("У вас актуальная версия.");
                return Ok(());
            }
            println!("Доступны обновления!");
            if ask_yn("Применить обновления (git pull)?", true) {
                do_update()?;
            }
            Ok(())
        }
        _ => {
            if status.reachable {
                println!("Удалённый HEAD: {}", short(status.remote_head.as_deref().unwrap_or("?")));
                println!("Локальный git-репозиторий не найден — сравнить коммиты нельзя.");
            } else {
                println!("Не удалось достучаться до репозитория (нет сети?).");
            }
            Ok(())
        }
    }
}

/// `run <игра>`: запускает игру.
fn cmd_run(args: &[String]) -> Result<(), String> {
    let game = args.first().ok_or("usage: rl-launcher run <game.rgl|binary>")?;
    do_run(game)
}

/// Короткий вид хеша (первые 7 символов).
fn short(hash: &str) -> &str {
    &hash[..hash.len().min(7)]
}

// ---- Интерактивное меню ------------------------------------------------------

/// Главный лаунчер-меню: показывает состояние и предлагает действия.
fn menu() -> Result<(), String> {
    println!("╔══════════════════════════════════════════╗");
    println!("║   rl-launcher {} — {}   ", env!("CARGO_PKG_VERSION"), detect_os());
    println!("╚══════════════════════════════════════════╝");
    println!();

    // Состояние зависимостей.
    let list = check_prereqs();
    println!("Окружение:");
    for p in &list {
        let mark = if p.ok { "✓" } else { "✗" };
        match &p.version {
            Some(v) => println!("  {} {} — {}", mark, p.name, v),
            None => println!("  {} {} — не найден ({})", mark, p.name, p.hint),
        }
    }
    println!();

    // Обновления.
    let upd = check_update();
    if upd.reachable && !upd.up_to_date {
        println!("⚠ Доступна новая версия движка — выберите «обновить».");
    } else if upd.reachable {
        println!("✓ Версия актуальна ({})", upd.local_version);
    } else {
        println!("• Репозиторий недоступен — проверка обновлений пропущена.");
    }
    println!();

    loop {
        println!("Что сделать?");
        println!("  1) Проверить систему");
        println!("  2) Установить движок");
        println!("  3) Обновить движок");
        println!("  4) Запустить игру");
        println!("  0) Выход");
        let choice = read_line("> ");
        match choice.as_str() {
            "1" => cmd_check()?,
            "2" => cmd_install(&[])?,
            "3" => cmd_update()?,
            "4" => {
                let game = read_line("Путь к игре (.rgl или бинарник): ");
                if game.is_empty() {
                    println!("Не введено — пропуск.");
                } else if let Err(e) = do_run(&game) {
                    println!("Ошибка: {}", e);
                }
            }
            "0" | "" | "q" | "quit" => {
                println!("Пока!");
                return Ok(());
            }
            other => println!("Неизвестный выбор '{}'.", other),
        }
        println!();
    }
}

// ---- Тесты -------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_os_is_non_empty() {
        let os = detect_os();
        assert!(!os.is_empty());
        // На маке/линуксе/винде — известные имена; остальное — сырое значение.
        assert!(
            ["macOS", "Linux", "Windows", "Android", "iOS", "FreeBSD"].contains(&os)
                || os == std::env::consts::OS,
            "unexpected os name: {}",
            os
        );
    }

    #[test]
    fn engine_bin_name_matches_platform() {
        let name = engine_bin_name();
        if cfg!(windows) {
            assert_eq!(name, "rlc.exe");
        } else {
            assert_eq!(name, "rlc");
        }
    }

    #[test]
    fn parse_ls_remote_extracts_hash() {
        let out = "a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2\tHEAD\n";
        assert_eq!(
            parse_ls_remote(out.as_bytes()),
            Some("a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2".to_string())
        );
    }

    #[test]
    fn parse_ls_remote_handles_empty() {
        assert_eq!(parse_ls_remote(b""), None);
        assert_eq!(parse_ls_remote(b"\n\n"), None);
        assert_eq!(parse_ls_remote(b"\tHEAD\n"), None);
    }

    #[test]
    fn short_hash_truncates() {
        assert_eq!(short("abcdef123456789"), "abcdef1");
        assert_eq!(short("abc"), "abc");
    }

    #[test]
    fn check_prereqs_lists_core_tools() {
        let list = check_prereqs();
        let names: Vec<&str> = list.iter().map(|p| p.name).collect();
        assert_eq!(names, vec!["cargo", "rustc", "git", "rlc"]);
        // git почти всегда доступен в окружении сборки.
        assert!(list.iter().any(|p| p.name == "git" && p.ok));
    }

    #[test]
    fn update_status_has_local_version() {
        let s = UpdateStatus {
            local_version: "0.3.0".into(),
            local_head: Some("aaa".into()),
            remote_head: Some("aaa".into()),
            reachable: true,
            up_to_date: true,
        };
        assert!(s.up_to_date);
        assert_eq!(s.local_version, "0.3.0");
    }

    #[test]
    fn find_rlc_prefers_sibling_dir() {
        // Ищем rlc в папке, где лежит «лаунчер»: если рядом есть rlc —
        // find_rlc должен вернуть именно его (сценарий переносного запуска).
        let dir = std::env::temp_dir().join(format!("rl-launcher-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = engine_bin_name();
        let fake = dir.join(&exe);
        std::fs::write(&fake, b"").unwrap();

        let found = find_rlc_impl(Some(&dir));
        assert!(found.is_ok(), "rlc рядом с лаунчером не найден: {:?}", found);
        assert_eq!(found.unwrap(), fake);

        // Пустой каталог — rlc там не лежит; поиск либо находит в другом
        // месте, либо честно сообщает об отсутствии, но не паникует.
        let empty = std::env::temp_dir().join(format!("rl-launcher-empty-{}", std::process::id()));
        std::fs::create_dir_all(&empty).unwrap();
        let _ = find_rlc_impl(Some(&empty));

        let _ = std::fs::remove_file(&fake);
        let _ = std::fs::remove_dir(&dir);
        let _ = std::fs::remove_dir(&empty);
    }
}