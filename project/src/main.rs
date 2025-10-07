#[derive(Debug)]
struct Account {
    id: u32,
    owner: String,
    balance: f64,
}

#[derive(Debug)]
enum TransactionError {
    NegativeAmount,
    LowBalance,
}

impl Account {
    // Constructor
    fn new(id: u32, owner: &str) -> Self {
        Account {
            id,
            owner: owner.to_string(),
            balance: 0.0,
        }
    }

    // Deposit money
    fn deposit(&mut self, amount: f64) -> Result<(), TransactionError> {
        if amount <= 0.0 {
            return Err(TransactionError::NegativeAmount);
        }
        self.balance += amount;
        Ok(())
    }

    // Withdraw money
    fn withdraw(&mut self, amount: f64) -> Result<(), TransactionError> {
        if amount <= 0.0 {
            return Err(TransactionError::NegativeAmount);
        }
        if amount > self.balance {
            return Err(TransactionError::LowBalance);
        }
        self.balance -= amount;
        Ok(())
    }

    // Display account info
    fn display(&self) {
        println!("-----------------------------");
        println!("Account ID: {}", self.id);
        println!("Owner: {}", self.owner);
        println!("Balance: ${:.2}", self.balance);
        println!("-----------------------------");
    }
}

fn main() {
    let mut alice = Account::new(1, "Alice");
    let mut bob = Account::new(2, "Bob");

    println!("Initial account info:");
    alice.display();
    bob.display();

    // Deposits
    alice
        .deposit(500.0)
        .unwrap_or_else(|e| println!("Deposit failed: {:?}", e));
    bob.deposit(300.0)
        .unwrap_or_else(|e| println!("Deposit failed: {:?}", e));

    // Withdrawals
    alice
        .withdraw(200.0)
        .unwrap_or_else(|e| println!("Withdrawal failed: {:?}", e));
    if let Err(e) = bob.withdraw(500.0) {
        println!("Bob's withdrawal failed: {:?}", e);
    }

    println!("\nUpdated account info:");
    alice.display();
    bob.display();

    // Test error cases
    println!("\nTesting error cases:");
    if let Err(e) = alice.deposit(-50.0) {
        println!("Error: {:?}", e);
    }
    if let Err(e) = bob.withdraw(-20.0) {
        println!("Error: {:?}", e);
    }
    if let Err(e) = bob.withdraw(1000.0) {
        println!("Error: {:?}", e);
    }
}
