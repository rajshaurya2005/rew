pub mod budget;
pub mod config;
pub mod db;
pub mod dedup;
pub mod error;
pub mod mirror;
pub mod ports;
pub mod precheck;
pub mod repo;
pub mod report;
pub mod scrub;
pub mod types;

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use sqlx::Row;
    use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

    #[tokio::test]
    async fn initial_migration_applies_cleanly_in_memory() {
        let opts = SqliteConnectOptions::from_str("sqlite::memory:")
            .unwrap()
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(opts)
            .await
            .unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        let sql = concat!(
            "SELECT name FROM sqlite_master ",
            "WHERE type = 'table' AND name NOT LIKE 'sqlite_%' AND name NOT LIKE '_sqlx_%'"
        );
        let rows = sqlx::query(sql).fetch_all(&pool).await.unwrap();
        let mut tables: Vec<String> = rows
            .into_iter()
            .map(|r| r.get::<String, _>("name"))
            .collect();
        tables.sort();
        assert_eq!(
            tables,
            vec![
                "artifacts",
                "code_only_findings",
                "events",
                "llm_calls",
                "oracles",
                "runs",
                "secret_hits",
                "semgrep_hits",
                "supply_chain_issues",
                "suspects",
                "verified_findings",
            ]
        );
    }
}
