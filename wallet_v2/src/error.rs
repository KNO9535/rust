#[derive(Debug)]
pub enum WalletError {
    InvalidAmount,
    AccountAlreadyExists(String),
    AccountNotFound(String),
    InsufficientFunds{available: u64, requested: u64},
}

