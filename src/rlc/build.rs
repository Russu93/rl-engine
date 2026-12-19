//! Запуск `cargo` для компиляции сгенерированного крейта в нативный бинарник.
//!
//! Этот модуль — тонкая обёртка над внешним процессом `cargo`. Вывод cargo
//! пробрасывается напрямую в stdout/stderr пользователя, чтобы он видел ход
//! сборки.

use super::codegen::slugify;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Собирает крейт в [`crate_dir`] в release-режиме и возвращает путь к
/// бинарнику.
///
/// Имя бинарника совпадает с slug'ом названия игры (см.
/// [`slugify`](super::codegen::slugify)).
pub fn build_release(crate_dir: &Path, title: &str) -> Result<PathBuf, String> {
    let slug = slugify(title);
    // Запускаем `cargo build --release` в каталоге крейта.
    // Stdio::inherit пробрасывает вывод cargo напрямую пользователю.
    let status = Command::new("cargo")
        .arg("build")
        .arg("--release")
        .current_dir(crate_dir)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|e| format!("failed to run cargo: {}", e))?;
    if !status.success() {
        return Err("cargo build failed".into());
    }
    // Готовый бинарник лежит в target/release/<slug>.
    let bin = crate_dir.join("target").join("release").join(&slug);
    if !bin.exists() {
        return Err(format!("expected binary not found: {}", bin.display()));
    }
    Ok(bin)
}

/// Копирует файл `from` в `to`, заменяя существующий.
///
/// При необходимости создаёт родительский каталог `to`.
pub fn copy_binary(from: &Path, to: &Path) -> Result<(), String> {
    if let Some(parent) = to.parent() {
        // Создаём каталог, только если он не пустой (иначе это корень).
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create output dir: {}", e))?;
        }
    }
    std::fs::copy(from, to).map_err(|e| format!("cannot write output: {}", e))?;
    Ok(())
}