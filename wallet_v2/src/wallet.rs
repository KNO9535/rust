use crate::error::WalletError;
use crate::transaction::{TransactionType, Transaction};
use std::collections::HashMap;

struct Account {
    balance: u64,
    history: Vec<Transaction>,
}

pub struct Wallet {
    accounts: HashMap<String, Account>,
}

impl Wallet {
    pub fn new() -> Wallet {
        Wallet {
            accounts,
        }
    }

    pub fn create_account(&mut self, name: &str) -> Result<(), WalletError> {
        if self.accounts.contains_key(name) {
            return Err(WalletError::AccountAlreadyExists(name.to_string()));
        }else{
            self.accounts.insert(name.to_string(), 
                                 Account {
                                     balance: 0, 
                                     history: Vec::new()
                                    }
                                );
        }
        Ok(())
    }

    pub fn deposit(&mut self, account_name: &str, amount: u64, note: &str) -> Result<(), WalletError> {
        if amount == 0 {
            return Err(WalletError::InvalidAmount);
        }

        if let Some(account) = self.accounts.get_mut(account_name){
            account.balance += amount;
            account.history.push(Transaction::new(TransactionType::Deposit, amount, note));
            Ok(())
        }else {
            Err(WalletError::AccountNotFound(account_name.to_string()))
        }
    }
}