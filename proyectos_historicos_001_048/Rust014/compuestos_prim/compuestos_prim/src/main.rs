fn main() {
    let tup = (42, (), "Hola, Rust");

    // Imprimir la tupla completa
    println!("{:?}", tup);

    // Acceder a los elementos de la tupla
    let (x, y, z) = tup;
    println!("El valor de x es: {}", x);
    println!("El valor de y es: {:?}", y); // Unidad: imprime `()`
    println!("El valor de z es: {}", z);
}

/*fn main() {
    let tup = (234, 3.2, 'A');

    let (x, y, z) = tup;

    println!("El valor de x es: {x}");
    println!("El valor de y es: {y}");
    println!("El valor de z es: {z}");
}*/

/*fn main() {
    let tup: (i32, f64, char) = (5234, 3.2, 'A');

    let distancia = tup.0;

    let velocidad = tup.1;

    let clave = tup.2;

    println!("El valor de distancia es: {distancia}");
    println!("El valor de velocidad es: {velocidad}");
    println!("El valor de clave es: {clave}");
}*/

/*fn main() {
    let tup1 = (10, "Hola", true); // Inferencia completa
    println!("{:?}", tup1);

    let tup2: (i32, f64, char) = (5234, 3.2, 'A'); // Tipo completo anotado
    println!("{:?}", tup2);
}*/
