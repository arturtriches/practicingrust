fn main() {
    println!("Hello, world!");

    another_function();
    show_numbers(5, 'c');
}

fn another_function() {
    println!("Outra função.");
}

//define tipo do param igual define tipo da lista
fn show_numbers(x: i32, un: char) {
    println!("x is {x}{un}.")
}
