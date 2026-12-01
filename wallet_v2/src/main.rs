use wallet_v2::wallet::Wallet;

fn main() {
    let mut wallet = Wallet::new();

    wallet.create_account("glowne").unwrap();
    wallet.create_account("oszczednosci").unwrap();

    wallet.deposit("glowne", 2000, "wyplata").unwrap();
    wallet.withdraw("glowne", 350, "zakupy").unwrap();
    wallet.transfer("glowne", "oszczednosci", 500).unwrap();

    println!("duplikat konta: {:?}", wallet.create_account("glowne"));
    println!("kwota 0: {:?}", wallet.deposit("glowne", 0, "test"));
    println!("za malo srodkow: {:?}", wallet.withdraw("glowne", 5000, "auto"));
    println!("brak konta: {:?}", wallet.balance_of("wakacje"));

    println!();
    wallet.print_statement("glowne").unwrap();
    println!();
    wallet.print_statement("oszczednosci").unwrap();

    println!("\nLaczne saldo: {} zł", wallet.total_balance());
}