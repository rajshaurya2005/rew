use thiserror::Error;

#[derive(Debug, Error)]
pub enum RewError {
    #[error("configuration error: {0}")]
    Config(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("git error: {0}")]
    Git(String),
    #[error("sandbox error: {0}")]
    Sandbox(String),
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("migration error: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
    #[error("serialization error: {0}")]
    Serialization(String),
    #[error("tier 1 supply-chain hard stop: {0}")]
    SupplyChainHardStop(String),
    #[error("secret isolation violation: {0}")]
    SecretLeak(String),
    #[error("budget exhausted: {0}")]
    BudgetExceeded(String),
    #[error("llm provider error: {0}")]
    Llm(String),
    #[error("oracle error: {0}")]
    Oracle(String),
    #[error("validation error: {0}")]
    Validation(String),
    #[error("run cancelled")]
    Cancelled,
    #[error("internal error: {0}")]
    Internal(String),
}

pub type RewResult<T> = Result<T, RewError>;
