mod game;
use std::io;
use colored::*;

fn main() {
    let mut round_counter = 0;
    loop{
        println!("Do you want to play {} Blackjack? \t (y)es/(n)o", if round_counter == 0 {""} else {"another round of"});
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().to_lowercase().as_str() {
            "y" => { print!("\n\n"); game::play(); round_counter += 1},
            "n" => { println!("\nThanks for playing!"); break},
            _ => println!("\nInvalid input, please enter '{}' or '{}'.", "y".yellow(), "n".yellow()),
        }

    }
}
