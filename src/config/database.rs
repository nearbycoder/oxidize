use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "sqlite",
            ConnectionConfig::new("sqlite://storage/app/database.sqlite?mode=rwc")
                .max_connections(32)
                .initialize(
                    "PRAGMA journal_mode = WAL; \
                     PRAGMA synchronous = NORMAL; \
                     PRAGMA busy_timeout = 5000; \
                     PRAGMA temp_store = MEMORY; \
                     PRAGMA mmap_size = 268435456; \
                     PRAGMA cache_size = -64000;",
                ),
        )
        .add_connection(
            "postgres",
            ConnectionConfig::new("postgres://postgres@127.0.0.1/oxidize").max_connections(32),
        )
        .apply_env(env);

    database
}
