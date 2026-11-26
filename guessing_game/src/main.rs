use std::io;
use std::cmp::Ordering;
use rand::prelude::*;

fn main() {
    println!("Advinhe o número.");

    let num_aleatorio = rand::rng()
    .random_range(1..=100);

    loop {
        println!("Escolha um número: ");

        let mut chute = String::new();

        io::stdin()
        .read_line(&mut chute)
        .expect("Não conseguiu ler a linha!");

        let chute: u32 = match chute.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("Você chutou {chute}");

        match chute.cmp(&num_aleatorio) {
            Ordering::Less => println!("Mais alto!"),
            Ordering::Greater => println!("Mais baixo!"),
            Ordering::Equal => {
                println!("Acertou!!!");
                break;
            }
        }
    }
}