fn main() {
    let mensaje = String::from("¡Hola, mundo!");

    let (nuevo_mensaje, longitud) = calcular_longitud(mensaje);

    println!("La longitud de '{nuevo_mensaje}' es {longitud}.");
}

fn calcular_longitud(texto: String) -> (String, usize) {
    let longitud = texto.len(); // len() devuelve la longitud de un String

    (texto, longitud)
}

/*fn main() {
    let cadena1 = da_propiedad();
    println!("cadena1: {}", cadena1);

    let cadena2 = String::from("¡Rust!");
    println!("Antes de mover cadena2: {}", cadena2);

    let cadena3 = toma_y_devuelve(cadena2);
    println!("cadena3: {}", cadena3);
}

fn da_propiedad() -> String {
    String::from("es tuyo")
}

fn toma_y_devuelve(una_cadena: String) -> String {
    println!("Recibido en toma_y_devuelve: {}", una_cadena);
    una_cadena
}*/

/*fn main() {
    // Llamamos a la función da_propiedad(), que nos devuelve un String
    let cadena1 = da_propiedad();
    println!("cadena1: {}", cadena1); // Usamos cadena1 para evitar advertencias

    // Creamos un String de manera normal
    let cadena2 = String::from("¡Rust!");
    println!("Antes de mover cadena2: {}", cadena2); // Mostrar antes del movimiento

    // Movemos cadena2 a toma_y_devuelve(), que nos retorna el mismo String
    let cadena3 = toma_y_devuelve(cadena2);
    println!("cadena3: {}", cadena3); // Usamos cadena3 después de recibirlo
}

// Función que devuelve un String, transfiriendo la propiedad
fn da_propiedad() -> String {
    String::from("es tuyo")
}

// Función que toma un String y lo devuelve, transfiriendo nuevamente la propiedad
fn toma_y_devuelve(una_cadena: String) -> String {
    println!("Recibido en toma_y_devuelve: {}", una_cadena); // Se usa dentro de la función
    una_cadena // Se devuelve, transfiriendo propiedad de regreso
}*/

/*fn main() {
    let mensaje = String::from("¡Hola, mundo!");
    toma_propiedad(mensaje);

    let numero = 42;
    hace_copia(numero);
}

fn toma_propiedad(texto: String) {
    println!("{texto}");
}

fn hace_copia(valor: i32) {
    println!("{valor}");
}*/

/*fn main() {
    let mensaje = String::from("¡Hola, mundo!"); // mensaje entra en el ámbito

    toma_propiedad(mensaje); // mensaje se mueve a la función...
                             // ... por lo que ya no es válido aquí

    let numero = 42; // numero entra en el ámbito

    hace_copia(numero); // numero se mueve a la función,
                        // pero como i32 implementa Copy, aún podemos usarlo después
} // Aquí, numero sale del ámbito, luego mensaje. Sin embargo, como mensaje fue movido,
  // no ocurre nada especial.

fn toma_propiedad(texto: String) {
    // texto entra en el ámbito
    println!("{texto}");
} // Aquí, texto sale del ámbito y se llama a `drop`. La memoria se libera.

fn hace_copia(valor: i32) {
    // valor entra en el ámbito
    println!("{valor}");
} // Aquí, valor sale del ámbito. No ocurre nada especial.*/
