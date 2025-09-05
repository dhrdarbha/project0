// you'll need these two imports to read input form the user
use std::io;
use std::io::Write;

fn main() {
    let secretWord = "lobster";
    let mut progress : Vec<char> = vec!['-'; secretWord.len()];
    let mut guesses = 5;

    println!("Welcome to CIS 1905 Hangman!");

    loop {
        println!("The word so far is {}", progress.iter().collect::<String>());
        println!("You have {} guesses left", guesses);

        print!("Please guess a letter: ");
        io::stdout().flush().expect("Error flushing stdout.");

        let mut guess = String::new();
        io::stdin().read_line(&mut guess).expect("Error reading line.");
        
        let c = match guess.chars().next() {
            Some(ch) => ch,
            None => continue,
        };

        let mut found = false;
        for (i, ch) in secretWord.chars().enumerate() {
            if(ch == c) {
                progress[i] = c;
                found = true;
            }
        }

        
        if !found {
            println!("Sorry, that letter is not in the word");
            guesses -= 1;
        }
        if !progress.contains(&'-') {
            println!("Congratulations you guessed the secret word: {}!", secretWord);
            break;
        }
        if guesses == 0 {
            println!("Sorry, you ran out of guesses!");
            break;
        }

    }
}
