use std::cmp::Ordering;
use std::io; //Ordering is an enum that has three variants: Less, Greater, and Equal. We will use this enum to compare the user's guess with the secret number.

fn main() {
    println!("Guess the number");

    let secret_number = rand::random_range(1..=100); //rand::random_range is a function that generates a random number in the given range. The range is specified using the ..= syntax, which means that the range includes both the start and end values. In this case, we want to generate a random number between 1 and 100, inclusive.

    loop {
        println!("Input your guess : ");

        let mut guess = String::new(); //variable is immutable by default, so we need to make it mutable by using mut keyword

        io::stdin()
            .read_line(&mut guess) //by default, read_line takes a reference to a string, so we need to use &mut guess to pass a mutable reference to the string
            .expect("Failed to read user input"); //read_line returns a Result type, which is an enum that can be either Ok or Err. We need to handle the error case by using expect method, which will panic if there is an error and print the message we provide

        //let guess_no=guess.parse().expect("Failed to parse");parse is a method that converts a string to a number. It returns a Result type, so we need to handle the error case by using expect method, which will panic if there is an error and print the message we provide. Also when we enter during input it will take the enter key as well, so we need to trim the string before parsing it to remove any whitespace characters.

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter valid input");
                continue;
            }
        }; //shadowing

        //match expression is used to compare the user's guess with the secret number. The cmp method returns an Ordering enum, which we can match against to determine if the guess is correct, too small, or too big. If the guess is correct, we print a message and break out of the loop. If the guess is too small or too big, we print a message and continue the loop to allow the user to guess again.
        match guess.cmp(&secret_number) {
            Ordering::Equal => {
                println!("You win!");
                break;
            }
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
        };
    }
}
