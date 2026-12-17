use rand::Rng;
use std::io;

fn main() {
    println!("¡Adivina el número!");

    let numero_secreto = rand::thread_rng().gen_range(1..=100);
    println!("El número secreto es: {numero_secreto}");

    println!("Por favor, introduce tu número.");

    let mut adivina = String::new();

    io::stdin()
        .read_line(&mut adivina)
        .expect("No se pudo leer la línea");

    println!("Tu predicción: {adivina}");
}
