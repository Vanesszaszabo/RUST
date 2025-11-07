use rand::seq::SliceRandom;
use rand::thread_rng;
use std::io;
use colored::*;

#[derive(Debug, Clone)]
struct Card {
    rank: String,
    value: u32,
}

struct Deck {
    cards: Vec<Card>,
}
// Egy új Deck Instance-t készít 52 lappal, minden laphoz hozzárendeli annak értékét
impl Deck {
    fn new() -> Self {
        let ranks = vec![
            ("2", 2), ("3", 3), ("4", 4), ("5", 5), ("6", 6),
            ("7", 7), ("8", 8), ("9", 9), ("10", 10), ("J", 10),
            ("Q", 10), ("K", 10), ("A", 11),
        ];

        // Map Closure, a Card egy új Instance lesz a mapolás során
        // Számunkra nem fontos, hogy milyen színű a lap, ezért csak meg4x-ezzük a 13 lapot.

        /*
        flat map:
        Creates an iterator that works like map, but flattens nested structure.
        The map adapter is very useful, but only when the closure argument produces values.
        If it produces an iterator instead, there’s an extra layer of indirection. flat_map() will remove this extra layer on its own.
        */

        /*
        let cards = ranks.iter().map(|(r, v)| Card {
            rank: r.to_string(),
            value: *v,
        }).collect();
        */

        let cards: Vec<Card> = ranks.iter()
            .flat_map(|(r, v)| {
                std::iter::repeat(Card {
                    rank: r.to_string(),
                    value: *v,
                }).take(4)
            })
            .collect();

        Deck { cards }
    }

    // a rand package-ben van .shuffle() (rand::seq::SliceRandom) method, ami összekeveri a lapokat
    fn shuffle(&mut self) {
        let mut rng = thread_rng();
        self.cards.shuffle(&mut rng);
    }

    // összekeverést követően mindig a pakli legfelső lapját fogja "teríteni"
    fn deal(&mut self) -> Card {
        self.cards.pop().unwrap()
    }
}

// végigmegy a kézben lévő lapokon és összegzi azok értékét
// Könnyedség kedvéért akármennyi Ace van a pakliban, azok értékét 11-ről 1-re redukálja mindaddig, míg a pakli összértéke <=21
fn calculate_hand_value(hand: &[Card]) -> u32 {
    let mut value = hand.iter().map(|card| card.value).sum::<u32>();
    let mut ace_count = hand.iter().filter(|card| card.rank == "A").count();

    while value > 21 && ace_count > 0 {
        value -= 10;
        ace_count -= 1;
    }

    value
}

// Megjeleníti a pakliban levő lapokat. <<hidden>> esetén az első lap: ?? jelenít meg (Dealer esetén)
fn display_hand(hand: &[Card], hidden: bool) {
    for (i, card) in hand.iter().enumerate() {
        if hidden && i == 0 {
            print!("?? ");
        } else {
            print!("{} ", card.rank);
        }
    }
    println!();
}

pub fn play() {
    let mut deck = Deck::new();
    deck.shuffle();

    let mut player_hand = vec![deck.deal(), deck.deal()];
    let mut dealer_hand = vec![deck.deal(), deck.deal()];

    // Closure
    let calculate_value = |hand: &[Card]| calculate_hand_value(hand);

    loop {
        println!("{}", "Your hand: ".green().bold());
        display_hand(&player_hand, false);
        println!("Value: {}", calculate_value(&player_hand).to_string().bright_blue().bold());

        println!("{}", "Dealer's hand: ".blue().bold().to_string().bright_blue().bold());
        display_hand(&dealer_hand, true);

        if calculate_value(&player_hand) == 21 {
            println!("{}","Blackjack! You win!".green().bold());
            return;
        }

        println!("Do you want to (h)it or (s)tand?");
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim() {
            "h" => player_hand.push(deck.deal()),
            "s" => break,
            _ => println!("\nInvalid input, please enter '{}' or '{}'.\n", "h".yellow(), "s".yellow()),
        }

        if calculate_value(&player_hand) > 21 {
            println!("{}", "Your hand exceeded 21. You lose!".red());
            return;
        }
    }

    loop {
        if calculate_value(&dealer_hand) < 16 {
            dealer_hand.push(deck.deal());
            continue
        }

        let current_value = calculate_value(&dealer_hand);
        let deck_size = deck.cards.len() as u32; // Get remaining cards in the deck

        // Calculate the probability of busting if the dealer draws a card
        let bust_prob = deck.cards.iter()
            .filter(|card| current_value + card.value > 21) // Count cards that would cause a bust
            .count() as u32;

        // Calculate the chance of busting
        let bust_chance = (bust_prob as f32 / deck_size as f32) * 100.0;

        // If bust chance is less than 50%, draw a card
        if bust_chance < 50.0 {
            dealer_hand.push(deck.deal());
        } else {
            break; // Otherwise, stop drawing
        }
    }

    println!("{}", "Dealer's hand: ".blue().bold());
    display_hand(&dealer_hand, false);
    println!("Value: {}", calculate_value(&dealer_hand).to_string().bright_blue().bold());

    let player_value = calculate_value(&player_hand);
    let dealer_value = calculate_value(&dealer_hand);

    if dealer_value > 21 || player_value > dealer_value {
        println!("{}", "You win!".green().bold());
    } else if player_value < dealer_value {
        println!("{}", "You lose!".red().bold());
    } else {
        println!("{}", "It's a tie!".yellow().bold());
    }

}
