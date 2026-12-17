fn main() {
    let nombres = ["Alicia", "Claude", "Bert", "Gepeto", "Eva"];

    for nombre in nombres.iter() {
        println!("¡Hola, {}!", nombre);
    }

    println!("Saludos enviados a todos.");
}

/*fn main() {
    let a = [10, 20, 30, 40, 50];

    for elemento in a {
        println!("el valor es: {elemento}");
    }
}*/

/*fn main() {
    let nombres = ["Alicia", "Claude", "Charlie", "David", "Eva"];

    for nombre in nombres.iter() {
        println!("Hola, {}!", nombre);
    }

    println!("Saludos enviados a todos.");
}*/

/*fn main() {
    let nombres = ["Alicia", "Claude", "Charlie", "David", "Eva"];
    let mut indice = 0;

    while indice < nombres.len() {
        println!("Hola, {}!", nombres[indice]);

        indice += 1;
    }

    println!("Saludos enviados a todos.");
}*/

/*fn main() {
    let mut pasos = 5;

    while pasos > 0 {
        println!("Quedan {pasos} pasos para llegar.");

        pasos -= 1;
    }

    println!("¡Has llegado a tu destino!");
}*/

/*fn main() {
    let x = 1;

    'loop_externo: loop {
        println!("x = {x}");
        let mut y = 1;

        'loop_interno: loop {
            if y == 2 {
                println!("  y = {y} (continue, salta a la siguiente iteración del loop interno)");
                y += 1;
                continue 'loop_interno;
            }

            println!("  y = {y}");

            if y == 4 {
                // Cambiamos la condición para que el loop interno corra más veces
                println!("  (break 'loop_externo, saliendo de ambos loops)");
                break 'loop_externo;
            }

            y += 1;

            if y > 5 {
                // Agregamos una salida natural al loop interno para evitar el error
                break 'loop_interno;
            }
        }
    }

    println!("Fin del programa.");
}*/

/*fn main() {
    let mut x = 1;

    loop {
        // Loop externo
        println!("x = {x}");
        let mut y = 1;

        loop {
            // Loop interno (antes era while)
            if y == 2 {
                println!("  y = {y} (continue, salta a la siguiente iteración del loop interno)");
                y += 1;
                continue; // Salta el resto de esta iteración y sigue en el loop interno
            }

            println!("  y = {y}");

            if y == 3 {
                println!("  (break, saliendo solo del loop interno)");
                break; // Sale del loop interno pero NO del externo
            }

            y += 1;
        }

        if x == 2 {
            println!("(break, saliendo del loop externo)");
            break; // Sale completamente del loop externo
        }

        x += 1;
    }

    println!("Fin del programa.");
}*/

/*fn main() {
    let mut numero = 0;

    let resultado = loop {
        numero += 1;

        if numero % 7 == 0 && numero % 5 == 0 {
            break; // No devuelve valor, es `()`
        }
    };

    println!("El resultado es: {:?}", resultado); // Usa {:?} para imprimir `()`
}*/

/*fn main() {
    let mut numero = 0;

    let resultado = loop {
        numero += 1;

        if numero % 7 == 0 && numero % 5 == 0 {
            break numero; // Se devuelve el número encontrado
        }
    };

    println!("El primer número divisible por 7 y 5 es: {}", resultado);
}*/

/*fn main() {
    loop {
        println!("Repetición infinita");
    }
}*/
