fn primera_palabra(frase: &String) -> &str {
    let bytes = frase.as_bytes();

    for (indice, &caracter) in bytes.iter().enumerate() {
        if caracter == b' ' {
            return &frase[0..indice];
        }
    }

    &frase[..]
}

fn main() {
    let mut frase = String::from("Bienvenido a Rust");

    let primera = primera_palabra(&frase);

    frase.clear();

    println!("Primera palabra: {}", primera);
}

/*fn primera_palabra(frase: &String) -> &str {
    let bytes = frase.as_bytes();

    for (indice, &caracter) in bytes.iter().enumerate() {
        if caracter == b' ' {
            return &frase[0..indice];
        }
    }

    &frase[..]
}

fn main() {
    let frase = String::from("Bienvenido a Rust");

    let primera = primera_palabra(&frase);

    println!("Primera palabra: {}", primera);
}*/

/*fn main() {
    let frase = String::from("bienvenido a Rust");

    let bienvenida = &frase[0..10];   // slice: "bienvenido"
    let lenguaje = &frase[13..17];    // slice: "Rust"

    println!("Primer slice: {}", bienvenida);
    println!("Segundo slice: {}", lenguaje);
}*/

/*fn primera_palabra(frase: &String) -> &str {
    let bytes = frase.as_bytes();

    for (indice, &caracter) in bytes.iter().enumerate() {
        if caracter == b' ' {
            return &frase[..indice];
        }
    }

    &frase[..]
}

fn main() {
    let frase = String::from("Bienvenido a Rust");

    let primera = primera_palabra(&frase);

    println!("Primera palabra: {}", primera);
}*/

/*fn main() {
    let frase = String::from("bienvenido a Rust");

    let bienvenida = &frase[0..10]; // slice: "bienvenido"
    let lenguaje = &frase[13..17]; // slice: "Rust"

    println!("Primer slice: {}", bienvenida);
    println!("Segundo slice: {}", lenguaje);
}*/

/*fn main() {
    let mut frase = String::from("hola desde Rust");

    let palabra = primera_palabra(&frase); // 'palabra' obtiene la posición de fin

    frase.clear(); // Ahora la cadena está vacía, pero 'palabra' sigue valiendo el índice inicial

    // 'palabra' contiene un índice ahora inválido, porque la frase se ha vaciado
    println!("La primera palabra termina en el índice: {}", palabra);
    println!("Primera palabra: {}", &frase[..palabra]);
    println!("Primera palabra: {}", &frase);
}

fn primera_palabra(frase: &String) -> usize {
    let bytes = frase.as_bytes();

    for (indice, &caracter) in bytes.iter().enumerate() {
        if caracter == b' ' {
            return indice;
        }
    }

    frase.len()
}*/

/*fn primera_palabra(texto: &String) -> usize {
    let bytes = texto.as_bytes();

    for (indice, &caracter) in bytes.iter().enumerate() {
        if caracter == b' ' {
            // El condicional busca el primer espacio.
            return indice;
        }
    }

    texto.len()
}

fn main() {
    let frase = String::from("Hola mundo desde Rust");
    let indice = primera_palabra(&frase);

    println!("La primera palabra termina en el índice: {}", indice);
    println!("Primera palabra: {}", &frase[..indice]);
}*/

/*fn primera_palabra(texto: &String) -> usize {
    ❶ let bytes = texto.as_bytes();

    for (❷indice, &caracter) in ❸ bytes.iter().enumerate() {
        ❹ if caracter == b',' { // Ahora busca una coma ',' en lugar de un espacio.
            return indice;
        }
    }

    ❺ texto.len()
}

fn main() {
    let frase = String::from("Hola,mundo,desde Rust");
    let indice = primera_palabra(&frase);

    println!("La primera palabra termina en el índice: {}", indice);
    println!("Primera palabra: {}", &frase[..indice]);
}*/
