use rand::Rng;
use std::cmp::Ordering;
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

    let adivina: u32 = adivina
        .trim()
        .parse()
        .expect("¡Por favor, escribe un número");

    println!("Tu predicción: {adivina}");

    match adivina.cmp(&numero_secreto) {
        Ordering::Less => println!("¡Muy pequeño!"),
        Ordering::Greater => println!("¡Muy grande!"),
        Ordering::Equal => println!("¡Has acertado!"),
    }
}
