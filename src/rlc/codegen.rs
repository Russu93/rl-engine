//! Генерация временного cargo-крейта, который вшивает `.rlpack` и запускает
//! игру через рантайм движка.
//!
//! Идея: скомпилированная игра — это обычный Rust-бинарник, чей `main.rs`
//! содержит одну строку: взять байты `.rlpack` (вшитые через `include_bytes!`)
//! и передать их [`rl_engine::run_from_pack`](crate::run_from_pack). Вся остальная логика живёт в
//! движке, поэтому генерируемый код тривиален.

use std::fs;
use std::path::Path;

/// Превращает произвольное название игры в безопасный slug для имени крейта
/// и бинарника.
///
/// Правила: только строчные латинские буквы и цифры; пробелы/дефисы/подчёркивания
/// превращаются в одинарное подчёркивание; если результат пуст — возвращаем
/// `"roguelike"`.
pub fn slugify(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if (ch == ' ' || ch == '-' || ch == '_') && !out.is_empty() && !out.ends_with('_')
        {
            out.push('_');
        }
    }
    // Убираем подчёркивания по краям.
    let out = out.trim_matches('_').to_string();
    if out.is_empty() {
        "roguelike".to_string()
    } else {
        out
    }
}

/// Записывает самодостаточный cargo-крейт в `crate_dir`.
///
/// Крейт состоит из:
///   * `Cargo.toml` — имя крейта = slug, зависимость от движка по пути;
///   * `src/main.rs` — тривиальная точка входа, зовущая [`run_from_pack`](crate::run_from_pack);
///   * `game.rlpack` — бинарные ресурсы игры (вшиваются через `include_bytes!`).
pub fn generate_crate(
    crate_dir: &Path,
    title: &str,
    pack_bytes: &[u8],
    engine_path: &Path,
) -> std::io::Result<()> {
    let slug = slugify(title);
    // Создаём структуру каталогов крейта.
    fs::create_dir_all(crate_dir.join("src"))?;

    // --- Cargo.toml ---
    // Зависимость оформляем как `rl_engine = { package = "rl-engine", path = ... }`,
    // потому что имя крейта в Cargo.toml движка — `rl-engine` (с дефисом), а
    // импортируется он как `rl_engine` (с подчёркиванием).
    let cargo_toml = format!(
        r#"[package]
name = "{slug}"
version = "0.1.0"
edition = "2021"

[dependencies]
rl_engine = {{ package = "rl-engine", path = "{engine}" }}

[profile.release]
opt-level = 2
"#,
        slug = slug,
        engine = engine_path.display()
    );
    fs::write(crate_dir.join("Cargo.toml"), cargo_toml)?;

    // --- src/main.rs ---
    // Точка входа: вшиваем ресурсы и запускаем игру. Ошибка печатается в stderr.
    let main_rs = r#"fn main() {
    // Архив ресурсов игры, вшитый на этапе компиляции тулчейном движка.
    const PACK: &[u8] = include_bytes!("../game.rlpack");
    if let Err(e) = rl_engine::run_from_pack(PACK) {
        eprintln!("{}: {}", env!("CARGO_PKG_NAME"), e);
        std::process::exit(1);
    }
}
"#;
    fs::write(crate_dir.join("src").join("main.rs"), main_rs)?;

    // --- game.rlpack ---
    // Сами бинарные ресурсы кладём в корень крейта, чтобы include_bytes! их нашёл.
    fs::write(crate_dir.join("game.rlpack"), pack_bytes)?;
    Ok(())
}