fn main() {
    // String literal (&str)
    let literal = "Hello, world!";
    println!("{}", literal);

    // Conversión a String y hacerlo mutable
    let mut tipo_string = String::from(literal);
    println!("{}", tipo_string);

    // Reemplazamos completamente el contenido
    tipo_string.clear(); // Borra el contenido actual
    tipo_string.push_str("¡Hola, Mundo!"); // Agrega la nueva cadena

    println!("{}", tipo_string);
}

/*fn main() {
    // Uso de string literal (&str)
    let literal = "Hello, world!";
    println!("{}", literal);

    // Conversión a String con String::from
    let tipo_string = String::from(literal);
    println!("{}", tipo_string);
}*/
