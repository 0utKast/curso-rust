use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("¡Adivina el número!");

    let numero_secreto = rand::thread_rng().gen_range(1..=100);

    // Variable que almacenará el número de intentos
    let mut intentos = 0;

    loop {
        println!("Por favor, introduce tu número.");

        let mut adivina = String::new();

        io::stdin()
            .read_line(&mut adivina)
            .expect("No se pudo leer la línea");

        println!("Tu predicción: {}", adivina.trim());

        // Intentamos convertir la entrada a número
        let adivina: u32 = match adivina.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("¡Error! Por favor, introduce un número válido.\n");
                continue;
            }
        };

        // Incrementamos el contador de intentos
        intentos += 1;

        match adivina.cmp(&numero_secreto) {
            Ordering::Less => println!("¡Muy pequeño!"),
            Ordering::Greater => println!("¡Muy grande!"),
            Ordering::Equal => {
                println!("¡Has ganado!");
                println!("Lo has logrado en {intentos} intento(s).");
                break;
            }
        }
    }
}
