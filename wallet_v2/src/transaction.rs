#[derive(Debug)]
pub enum TransactionType {
    Deposit,
    Withdraw,
}

#[derive(Debug)]
pub struct Transaction {
    pub kind: TransactionType,
    pub amount: u64,
    pub note: String,
}

impl Transaction {
    pub fn new(kind: TransactionType, amount: u64, note: &str) -> Transaction {
        Transaction {
            kind,
            amount,
            note: note.to_string(),
        }
    }

    pub fn summary(&self) -> String {
        let sign = match &self.kind {
            TransactionType::Deposit => "[+]",
            TransactionType::Withdraw =>   "[-]",
        };
        
         format!("{sign} {}zł - {}", self.amount, self.note)
    }
}