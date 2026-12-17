fn main() {
    // 1. Array: tamaño fijo, solo admite un tipo de dato
    let array = [10, 20, 30, 40];
    println!("Array inicial: {:?}", array);
    println!("Primer elemento del array: {}", array[0]);
    println!("Tamaño del array: {}", array.len());
    // array.push(50); // ❌ No se puede: los arrays no pueden cambiar de tamaño

    // 2. Tupla: mezcla distintos tipos, tamaño y tipos fijos
    let persona = ("Jesús", 45, true);
    println!("\nTupla persona: {:?}", persona);
    println!("Nombre: {}", persona.0);
    println!("Edad: {}", persona.1);
    println!("Activo: {}", persona.2);

    // 3. Vector: tamaño dinámico, solo admite un tipo pero puede crecer o decrecer
    let mut numeros = Vec::new(); // Vector vacío de enteros
    numeros.push(100);
    numeros.push(200);
    numeros.push(300);
    println!("\nVector inicial: {:?}", numeros);

    // Añadimos un elemento más al vector
    numeros.push(400);
    println!("Vector tras añadir un elemento: {:?}", numeros);

    // Mostramos su tamaño actual
    println!("Tamaño del vector: {}", numeros.len());

    // Podemos recorrer el vector con un bucle
    println!("Elementos del vector uno a uno:");
    for n in &numeros {
        println!("- {n}");
    }
}

