//! Тонкая обёртка над тулчейном `rlc`, реализованным в библиотеке.
//!
//! Вся логика компилятора живёт в `rl_engine::rlc`; здесь только вызов
//! [`cli_main`](rl_engine::rlc::cli_main), чтобы `cargo build` собрал
//! исполняемый файл `rlc`.

fn main() {
    rl_engine::rlc::cli_main();
}