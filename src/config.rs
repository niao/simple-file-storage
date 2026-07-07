use time::Duration;

// TODO: env сейчас читается в трех местах (main.rs, state.rs, app.rs) - напрашивается
// struct Config + Config::from_env() здесь, чтобы std::env::var жил в одном месте
pub const MAX_FILES: usize = 5;
pub const JWT_LIFESPAN: Duration = Duration::days(30);
// TODO: записать как 512 * 1000 * 1000, чтобы единицы были видны (или это должно быть
// 512 * 1024 * 1024?).
pub const BODY_LIMIT: usize = 512_000_000;