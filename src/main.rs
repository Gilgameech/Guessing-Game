use std::cmp::Ordering;
use std::io;

use rand::prelude::*;

fn main() {
    println!("Guess the number!!");

    let _secret_number = rand::rng().random_range(1..=100);

    loop {
        println!("Please input your Guess!!");

        let mut _guess = String::new();
        io::stdin().read_line(&mut _guess).expect("msg");

        println!("You guessed {_guess}");
        let _guess: u32 = match _guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        match _guess.cmp(&_secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
