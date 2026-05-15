use core::num;
use std::collections::HashMap;
use std::io::{self, Write};

fn input_ask(message: &str) -> String {
    println!("{}", message);
    print!("> ");
    io::stdout().flush().expect("Could not flush stdout");
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let input = input.trim();
    input.to_string()
}

fn main() {
    println!("Contact Book");
    let mut contacts: HashMap<String, String> = HashMap::new();

    loop {
        let input = input_ask("Choose an action?");

        match input.as_str() {
            "add" => {
                let name_input = input_ask("Please add the new contact name");
                if contacts.contains_key(&name_input) {
                    println!("Name already exists");
                    continue;
                }

                let number_input = input_ask("Please add the contact number");
                if let Ok(x) = number_input.parse::<u64>() {
                    println!("Contact for {} added successfully", name_input);
                    contacts.insert(name_input, number_input);
                } else {
                    println!("Phone number was not recognized, use a correct number")
                }
            }
            "edit" => {
                let mut input = input_ask("Which contact do you want to edit?");

                if let Some(contact) = contacts.get_mut(&input) {
                    let new_number = input_ask("Write new phone number");
                    if let Ok(x) = new_number.parse::<u64>() {
                        *contact = new_number;
                    } else {
                        println!("Phone number was not recognized, use a correct number");
                    }
                }
            }

            "remove" => {
                let target = input_ask("Which contact do you want to remove?");

                if let Some(old_number) = contacts.remove(&target) {
                    println!("Deleted {} (was {})", target, old_number);
                } else {
                    println!("Contact not found.");
                }
            }
            "list" => {
                println!("Your contacts{:?}", contacts)
            }
            "exit" => {
                println!("program closed");
                break;
            }
            _ => {
                println!("Function not found, use a defaultly set function")
            }
        }
    }
}
