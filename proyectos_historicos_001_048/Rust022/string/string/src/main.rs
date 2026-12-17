fn main() {
    let saludo1 = String::from("hola");
    let saludo2 = saludo1.clone();

    println!("saludo1 = {saludo1}, saludo2 = {saludo2}");
}

/*fn main() {
    let saludo1 = String::from("¡Hola, Rust!");
    let saludo2 = saludo1; // Se mueve la propiedad de saludo1 a saludo2

    // Intentar usar saludo1 aquí produciría un error de compilación:
    println!("saludo1: {}", saludo1);

    println!("saludo2: {}", saludo2);
}*/

/*fn main() {
    let numero1 = 100;
    let numero2 = numero1; // Se copia el valor de numero1 a numero2
    println!("numero1: {}, numero2: {}", numero1, numero2);
}*/

/*fn main() {
    let mut mensaje = String::from("Hola");
    println!(
        "Inicial: len: {}, capacity: {}",
        mensaje.len(),
        mensaje.capacity()
    );

    // Añadimos más contenido
    mensaje.push_str(" mundo");
    println!(
        "Después: len: {}, capacity: {}",
        mensaje.len(),
        mensaje.capacity()
    );
}*/

/*fn main() {
    {
        let s = String::from("hola"); // s es válida desde este punto en adelante

        println!("El valor de s es: {}", s); // Hacemos algo con s
    } // Este ámbito ha terminado, y s ya no es válida

    // println!("Intentando acceder a s: {}", s); // Esto daría un error porque s ya no existe
}*/

/*fn main() {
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
}*/

/*fn main() {
    // Uso de string literal (&str)
    let literal = "Hello, world!";
    println!("{}", literal);

    // Conversión a String con String::from
    let tipo_string = String::from(literal);
    println!("{}", tipo_string);
}*/
