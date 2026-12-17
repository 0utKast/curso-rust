fn main() {
    // Array: secuencia de valores del mismo tipo, tamaño fijo conocido en compilación.
    let array_enteros = [10, 20, 30, 40];
    println!("Array de enteros: {:?}", array_enteros);
    println!("Primer elemento del array: {}", array_enteros[0]);
    println!("Tamaño del array: {}", array_enteros.len());
    // array_enteros.push(50); // ❌ Esto provocaría un error de compilación: no se puede cambiar el tamaño

    // Tupla: puede mezclar varios tipos, tamaño y tipos fijos, también conocido en compilación.
    let persona = ("Jesús", 45, true);
    println!("Tupla persona: {:?}", persona);
    println!("Nombre: {}", persona.0);
    println!("Edad: {}", persona.1);
    println!("Activo: {}", persona.2);
    // persona.1 = 50; // ❌ Error: las tuplas son inmutables por defecto

    // Comentario final:
    println!("\nRecuerda:");
    println!(" - Los arrays tienen tamaño fijo y solo almacenan un tipo de dato.");
    println!(" - Las tuplas pueden mezclar varios tipos, pero su estructura es fija.");
}


