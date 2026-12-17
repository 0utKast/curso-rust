fn main() {
    let referencia_invalida = obtener_referencia();
}

fn obtener_referencia() -> &String {
    let saludo = String::from("¡Hola, Rust!");

    &saludo // Devuelve una referencia al valor local `saludo`
}

/*fn main() {
    let referencia_invalida = obtener_referencia();
    println!("{referencia_invalida}");
}

fn obtener_referencia() -> String {
    let saludo = String::from("¡Hola, Rust!");

    saludo // Devuelve una referencia al valor local `saludo`
}*/

/*fn main() {
    let mut mensaje = String::from("Hola");

    let ref1 = &mensaje; // no hay problema
    let ref2 = &mensaje; // no hay problema
    println!("{ref1} y {ref2}");
    // Las variables ref1 y ref2 no se usarán después de este punto.

    let ref3 = &mut mensaje; // no hay problema
    println!("{ref3}");
}*/

/*fn main() {
    let mut mensaje = String::from("Hola");

    let ref1 = &mensaje; // no hay problema
    let ref2 = &mensaje; // no hay problema
    let ref3 = &mut mensaje; // GRAN PROBLEMA

    println!("{ref1}, {ref2} y {ref3}");
}*/

/*fn main() {
    let mut mensaje = String::from("Hola, mundo");

    {
        let ref1 = &mut mensaje;
        println!("{}", ref1); // ref1 se usa dentro del bloque
    } // ref1 sale de alcance aquí, permitiendo una nueva referencia mutable

    let ref2 = &mut mensaje;
    println!("{}", ref2); // Ahora es seguro usar ref2
}*/

/*fn main() {
    let mut mensaje = String::from("Hola, mundo");

    let ref1 = &mut mensaje;
    let ref2 = &mut mensaje; // ❌ ERROR: segunda referencia mutable activa al mismo tiempo

    println!("{}, {}", ref1, ref2);
}*/
