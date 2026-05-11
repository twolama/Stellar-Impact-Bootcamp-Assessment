use std::io::{self, Write};

#[derive(Debug, Clone)]
struct Bill {
    name: String,
    amount: f64,
}

#[derive(Debug)]
struct BillManager {
    bills: Vec<Bill>,
}

impl BillManager {
    fn new() -> Self {
        BillManager { bills: Vec::new() }
    }

    fn add_bill(&mut self, name: String, amount: f64) {
        self.bills.push(Bill { name, amount });
        println!("✅ Bill added successfully!");
    }

    fn view_bills(&self) {
        if self.bills.is_empty() {
            println!("No bills yet.");
            return;
        }

        println!("\n--- Your Bills ---");
        for (i, bill) in self.bills.iter().enumerate() {
            println!("{}. {} - ${:.2}", i + 1, bill.name, bill.amount);
        }
        println!("Total: ${:.2}", self.total_amount());
    }

    fn total_amount(&self) -> f64 {
        self.bills.iter().map(|b| b.amount).sum()
    }

    fn remove_bill(&mut self, index: usize) -> bool {
        if index < self.bills.len() {
            let removed = self.bills.remove(index);
            println!("🗑️  Removed: {} - ${:.2}", removed.name, removed.amount);
            true
        } else {
            false
        }
    }

    fn edit_bill(&mut self, index: usize, new_name: String, new_amount: f64) -> bool {
        if let Some(bill) = self.bills.get_mut(index) {
            let old_name = bill.name.clone();
            bill.name = new_name;
            bill.amount = new_amount;
            println!("✏️  Updated '{}' successfully!", old_name);
            true
        } else {
            false
        }
    }
}

fn get_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn get_float(prompt: &str) -> f64 {
    loop {
        let input = get_input(prompt);
        match input.parse::<f64>() {
            Ok(num) if num >= 0.0 => return num,
            _ => println!("Please enter a valid positive number."),
        }
    }
}

fn main() {
    let mut manager = BillManager::new();
    println!("💰 Welcome to the Interactive Bill Manager!");

    loop {
        println!("\n=== Main Menu ===");
        println!("1. Add a bill");
        println!("2. View bills");
        println!("3. Remove a bill");
        println!("4. Edit a bill");
        println!("5. Exit");

        let choice = get_input("Enter your choice (1-5): ");

        match choice.as_str() {
            "1" => {
                let name = get_input("Enter bill name: ");
                let amount = get_float("Enter amount ($): ");
                manager.add_bill(name, amount);
            }
            "2" => {
                manager.view_bills();
            }
            "3" => {
                manager.view_bills();
                if !manager.bills.is_empty() {
                    let index = get_input("Enter bill number to remove: ")
                        .parse::<usize>()
                        .unwrap_or(0);
                    if index == 0 || !manager.remove_bill(index - 1) {
                        println!("❌ Invalid bill number.");
                    }
                }
            }
            "4" => {
                manager.view_bills();
                if !manager.bills.is_empty() {
                    let index = get_input("Enter bill number to edit: ")
                        .parse::<usize>()
                        .unwrap_or(0);

                    if index == 0 || index > manager.bills.len() {
                        println!("❌ Invalid bill number.");
                        continue;
                    }

                    let new_name = get_input("Enter new name (or press Enter to keep current): ");
                    let current_amount = manager.bills[index - 1].amount;
                    let new_amount = if let Ok(_) = new_name.parse::<f64>() {
                        // If user entered number by mistake
                        current_amount
                    } else {
                        get_float("Enter new amount ($): ")
                    };

                    let final_name = if new_name.trim().is_empty() {
                        manager.bills[index - 1].name.clone()
                    } else {
                        new_name
                    };

                    manager.edit_bill(index - 1, final_name, new_amount);
                }
            }
            "5" => {
                println!("👋 Goodbye!");
                break;
            }
            _ => println!("❌ Invalid choice. Please try again."),
        }
    }
}