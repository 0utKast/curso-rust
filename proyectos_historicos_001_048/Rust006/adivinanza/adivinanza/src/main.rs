use std::io;

fn main() {
    println!("¡Adivina el número!");

    println!("Por favor, introduce tu número.");

    let mut adivina = String::new();

    io::stdin()
        .read_line(&mut adivina)
        .expect("No se pudo leer la línea");

    println!("Has adivinado: {}", adivina);
}
