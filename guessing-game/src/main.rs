
use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main() {
    println!("WELCOME TO GUESSING GAME !");
    let secret_number = rand::thread_rng().gen_range(1..=100);

    println!("Your secret number is {secret_number}");
    loop {
         println!("PLEASE INPUT YOUR GUESS:-");



        let mut guess = String::new();

        io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please Enter Numbers Only");
                continue;
            },
        };
    
       println!("You guessed: {guess}");
       match guess.cmp(&secret_number) {
           Ordering::Less => println!("Too Small!"),
           Ordering::Greater => println!("Too Big"),
           Ordering::Equal => {
            println!("You win!");
            break;

           }
            }

    }

}
