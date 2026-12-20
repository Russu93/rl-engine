//! Тонкая обёртка над лаунчером `rl-launcher`, реализованным в библиотеке.
//!
//! Вся логика лаунчера живёт в `rl_engine::launcher`; здесь только вызов
//! [`cli_main`](rl_engine::launcher::cli_main), чтобы `cargo build` собрал
//! исполняемый файл `rl-launcher`.

fn main() {
    rl_engine::launcher::cli_main();
}