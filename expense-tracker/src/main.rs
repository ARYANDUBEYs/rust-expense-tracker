use std::io::{self, Write};
use std::fs;
use serde::{Serialize, Deserialize};
#[derive(Debug, Serialize, Deserialize)]
struct Expense {
    description: String,
    amount: f64,
}
fn save_expenses(expenses: &Vec<Expense>) {
    let json_text = serde_json::to_string_pretty(expenses).expect("Failed to convert");
fs::write("expenses.json", json_text).expect("Failed to save");
}
fn load_expenses() -> Vec<Expense> {
    match fs::read_to_string("expenses.json") {
        Ok(content) => serde_json::from_str(&content).expect("Failed to parse"),
        Err(_) => vec![],
    }
}
fn main() {
    let mut expenses: Vec<Expense> = load_expenses();
    loop{
        println!("1. Add Expense\n");
        println!("2. View Expense\n");
        println!("3. View Total\n");
        println!("4. Quit\n");
        print!("> ");
        io::stdout().flush().unwrap();
        let mut choice_str = String::new();
        io::stdin().read_line(&mut choice_str).expect("Failed to read that.");
        let choice: char = match choice_str.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Invalid amount. Enter a amount");
                continue;
            },
        };
        match choice {
            '1' => {
                print!("Description: ");
        io::stdout().flush().unwrap();
        let mut detail = String::new();
        io::stdin().read_line(&mut detail).expect("Failed to read line");
        let description = detail.trim();
        print!("Amount: ");
        io::stdout().flush().unwrap();
        let mut amount_str = String::new();
        io::stdin().read_line(&mut amount_str).expect("Failed to read line");
        let amount: f64 = match amount_str.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Invalid amount. Enter a amount");
                continue;
            },
        };
        expenses.push(Expense { description: description.to_string(), amount, });
        save_expenses(&expenses);
        println!("Expense saved!");
            }

        '2' => {
            for item in &expenses {
                println!("Description: {}, \n Amount: {}", item.description, item.amount);
            }
        }
        '3' => {
            let mut sum : f64 = 0.00;
            for item in &expenses {
                sum += item.amount;
            }
            println!("Total: {}", sum);
        }
        '4'  => {
            break;
        }
        _ => {
            println!("Invalid choice \n");
        }
        }
        
    }
    
}