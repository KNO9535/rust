use crate::error::WalletError;
use crate::transaction::{TransactionType, Transaction};
use std::collections::HashMap;

#[derive(Debug)]
struct Account {
    balance: u64,
    history: Vec<Transaction>,
}

#[derive(Debug)]
pub struct Wallet {
    accounts: HashMap<String, Account>,
}

impl Wallet {
    pub fn new() -> Wallet {
        Wallet {
            accounts: HashMap::new(),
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

    pub fn withdraw(&mut self, account_name: &str, amount: u64, note: &str) -> Result<(), WalletError> {
        if amount == 0 {
            return Err(WalletError::InvalidAmount);
        }

        if let Some(account) = self.accounts.get_mut(account_name){
            if account.balance < amount {
                return Err(WalletError::InsufficientFunds { available: account.balance, requested: amount});
            }else{
                account.balance -= amount;
                account.history.push(Transaction::new(TransactionType::Withdraw, amount, note));
            }
        }else {
            return Err(WalletError::AccountNotFound(account_name.to_string()));
        };
        Ok(())
    }

    pub fn transfer(&mut self, from: &str, to: &str, amount: u64) -> Result<(), WalletError> {
        if !self.accounts.contains_key(to) {
            return Err(WalletError::AccountNotFound(to.to_string()));
        }

        self.withdraw(from, amount, "Przelew")?; 
        self.deposit(to, amount, "Przelew przychodzacy")?;
        Ok(())
    }

    pub fn balance_of(&self, account_name: &str) -> Result<u64, WalletError> {
        if let Some(account) = self.accounts.get(account_name) {
            return Ok(account.balance)
        }else{
            return Err(WalletError::AccountNotFound(account_name.to_string()))
        }
    }

    pub fn total_balance(&self) -> u64 {
        let mut total_bal = 0;
        for (_, account) in &self.accounts {
            total_bal += account.balance;
        }

        total_bal
    }

    pub fn print_statement(&self, account_name: &str) -> Result<(), WalletError> {
        if let Some(account) = self.accounts.get(account_name){
            println!("{}: {}zl", account_name, account.balance);
            for tx in &account.history {
                println!("{}", tx.summary());
            }
            Ok(())
        }else{
            return Err(WalletError::AccountNotFound(account_name.to_string()));
        }
    }
}