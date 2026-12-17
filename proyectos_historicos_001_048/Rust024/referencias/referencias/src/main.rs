fn main() {
    let mut mensaje = String::from("Hola");

    modificar(&mut mensaje); // Pasamos una referencia mutable

    println!("{}", mensaje); // Salida: "Hola, mundo"
}

fn modificar(texto: &mut String) {
    texto.push_str(", mundo"); // Modifica la `String` agregando más texto
}

/*fn main() {
    let mensaje = String::from("Hola");

    modificar(&mensaje);
}

fn modificar(texto: &String) {
    texto.push_str(", mundo"); // Esto causará un error porque `texto` es una referencia inmutable
}*/

/*fn main() {
    let mensaje = String::from("¡Hola, mundo!");

    let longitud = calcular_longitud(&mensaje); // Funciona igual con &mensaje porque String se convierte en &str automáticamente

    println!("La longitud de '{mensaje}' es {longitud}.");
}

fn calcular_longitud(texto: &str) -> usize {
    texto.len()
}*/

/*fn main() {
    let mensaje = String::from("¡Hola, mundo!");

    let (nuevo_mensaje, longitud) = calcular_longitud(mensaje);

    println!("La longitud de '{nuevo_mensaje}' es {longitud}.");
}

fn calcular_longitud(texto: String) -> (String, usize) {
    let longitud = texto.len(); // len() devuelve la longitud de un String

    (texto, longitud)
}*/

/*fn main() {
    let mensaje = String::from("¡Hola, mundo!");

    let longitud = calcular_longitud(&mensaje); // Funciona igual con &mensaje porque String se convierte en &str automáticamente

    println!("La longitud de '{mensaje}' es {longitud}.");
}

fn calcular_longitud(texto: &str) -> usize {
    texto.len()
}*/
