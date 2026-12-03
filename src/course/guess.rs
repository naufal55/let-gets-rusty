use std::cmp::Ordering;

use crate::prelude::*;

pub fn guess_words() {
    let mut guess: String = String::new();
    let secret_number: i32 = rand::random_range(1..=101);
    println!("guess the number 1 - 100: ");
    io::stdin()
        .read_line(&mut guess)
        .expect("failed to read line");

    let num: i32 = guess.trim().parse::<i32>().expect("please fill the number ");

    match num.cmp(&secret_number){
        Ordering::Equal => println!("you win"),
        Ordering::Less => println!("you lose, you number less then rng"),
        Ordering::Greater => println!("you lose, you number greater then rng"),
                    
    }
    println!("you guessed : {} and rng {}", guess, secret_number);
}
