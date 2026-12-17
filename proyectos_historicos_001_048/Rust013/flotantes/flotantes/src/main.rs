fn main() {
    let letra: char = 'a'; // Letra alfabética
    let simbolo: char = '💻'; // Símbolo o emoji
    let numero: char = '1'; // Número como carácter
    let caracter_chino: char = '你'; // Carácter en chino (U+4F60, "tú")
    let caracter_arabe: char = 'م'; // Carácter en árabe (U+0645, "meem")

    println!("Ejemplo de caracteres individuales en Rust:");
    println!("Letra: {}", letra);
    println!("Símbolo: {}", simbolo);
    println!("Número como carácter: {}", numero);
    println!("Carácter en chino: {}", caracter_chino);
    println!("Carácter en árabe: {}", caracter_arabe);

    // Adicionalmente, mostrar información de tamaño
    println!("\nInformación adicional:");
    println!(
        "Tamaño de un 'char' en Rust: {} bytes",
        std::mem::size_of::<char>()
    );
}

/*fn main() {
    let t = true;
    let f: bool = false; // con anotación explícita de tipo

    // Imprimir el valor de las variables booleanas
    println!("El valor de t es: {}", t);
    println!("El valor de f es: {}", f);

    // Uso de booleanos en una condición
    if t {
        println!("t es verdadero");
    } else {
        println!("t es falso");
    }

    if f {
        println!("f es verdadero");
    } else {
        println!("f es falso");
    }
}*/

/*fn main() {
    // suma
    let sum = 5.3 + 10.2;
    println!("La suma de 5.3 y 10.2 es: {}", sum);

    // resta
    let diferencia = 95.5 - 4.3;
    println!("La diferencia entre 95.5 y 4.3 es: {}", diferencia);

    // multiplicación
    let producto = 4.4 * 30.7;
    println!("El producto de 4.4 y 30.7 es: {}", producto);

    // división
    let cociente = 56.7 / 32.2;
    println!("El cociente de 56.7 dividido por 32.2 es: {}", cociente);

    let cociente_truncado = (-5.3_f64 / 3.2_f64).trunc(); // Ahora especificamos f64
    println!(
        "El cociente truncado de -5.3 dividido por 3.2 es: {}",
        cociente_truncado
    );

    // resto
    let resto = 43.3 % 5.4;
    println!("El resto de 43.3 dividido por 5.4 es: {}", resto);
}*/

/*fn main() {
    let x = 2.0; // f64

    let y: f32 = 3.0; // f32
}*/
