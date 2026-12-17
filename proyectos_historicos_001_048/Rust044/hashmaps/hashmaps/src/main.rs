use std::collections::HashMap;
use std::hash::BuildHasherDefault;
use rustc_hash::FxHasher; // ejemplo de un crate externo

fn main() {
    // HashMap estándar con SipHash (seguro por defecto)
    let mut seguro = HashMap::new();
    seguro.insert("clave1", 42);

    // HashMap rápido usando un crate externo (FxHasher)
    let mut rapido: HashMap<_, _, BuildHasherDefault<FxHasher>> = 
        HashMap::default();
    rapido.insert("clave2", 100);

    println!("HashMap seguro: {:?}", seguro);
    println!("HashMap rápido: {:?}", rapido);
}




























/*use std::collections::HashMap;

fn main() {
    let frase = "hola mundo maravilloso mundo";
    let mut contador_palabras = HashMap::new();

    for palabra in frase.split_whitespace() {
        // Obtenemos el contador actual o insertamos 0 si es la primera vez
        let contador = contador_palabras.entry(palabra).or_insert(0);
        
        // Incrementamos el contador en 1
        *contador += 1;
    }

    println!("{:?}", contador_palabras); 
    // Resultado: {"hola": 1, "mundo": 2, "maravilloso": 1}
}*/














/*use std::collections::HashMap;

fn main() {
    let mut notas = HashMap::new();
    notas.insert(String::from("Luis"), 8);

    // Insertamos la nota solo si no existe aún el alumno
    notas.entry(String::from("Marta")).or_insert(9);
    notas.entry(String::from("Luis")).or_insert(10); // Luis ya tiene nota, no cambia

    println!("{:?}", notas); // {"Luis": 8, "Marta": 9}
}*/

















/*use std::collections::HashMap;

fn main() {
    let mut edades = HashMap::new();

    edades.insert(String::from("Ana"), 28);
    edades.insert(String::from("Ana"), 32); // Sobrescribimos la edad anterior (28 → 32)

    println!("{:?}", edades); // {"Ana": 32}
}*/





































/*use std::collections::HashMap;

fn crear_hashmap() -> HashMap<&String, &String> {
    let clave = String::from("Animal");
    let valor = String::from("Gato");

    let mut mapa = HashMap::new();
    mapa.insert(&clave, &valor);

    mapa // Aquí devolvemos el HashMap
    // clave y valor se eliminan al salir de este ámbito.
}

fn main() {
    let mi_hashmap = crear_hashmap(); // Intentamos usar el hashmap aquí.
    println!("{:?}", mi_hashmap);
}*/




















/*use std::collections::HashMap;

fn main() {
    // Creamos un HashMap para insertar copias usando clone()
    let mut map_clones = HashMap::new();

    // Creamos las variables originales
    let clave_original = String::from("Color");
    let valor_original = String::from("Rojo");

    // Insertamos copias de las variables usando clone()
    map_clones.insert(clave_original.clone(), valor_original.clone());

    // Ahora, clave_original y valor_original siguen siendo válidas
    println!("Originales válidas tras clone: {} -> {}", clave_original, valor_original);
    println!("HashMap con clones: {:?}", map_clones);

    // Creamos un HashMap para insertar referencias
    let mut map_referencias = HashMap::new();

    let clave_ref = String::from("Animal");
    let valor_ref = String::from("Gato");

    // Insertamos referencias (&) para no transferir propiedad
    map_referencias.insert(&clave_ref, &valor_ref);

    // clave_ref y valor_ref siguen siendo válidas después de insertar
    println!("Originales válidas tras referencia: {} -> {}", clave_ref, valor_ref);
    println!("HashMap con referencias: {:?}", map_referencias);
}*/












/*use std::collections::HashMap;

fn main() {
    let field_name = String::from("Color favorito");
    let field_value = String::from("Azul");

    let mut map = HashMap::new();
    map.insert(field_name, field_value);

    println!("{field_name}"); // ❌ Error: ¡field_name ya no es válido!
}*/



















/*use std::collections::HashMap;

fn main() {
    let field_name = String::from("Color favorito");
    let field_value = String::from("Azul");

    let mut map = HashMap::new();
    map.insert(field_name, field_value);

    // Ahora field_name y field_value ya no son válidos,
    // porque su propiedad ha pasado al HashMap.
}*/





















/*use std::collections::HashMap; // Importamos el tipo HashMap desde la biblioteca estándar

fn main() {
    // Creamos un nuevo Hash Map vacío
    let mut scores = HashMap::new();

    // Insertamos los puntajes iniciales de dos equipos usando insert
    scores.insert(String::from("Azul"), 10);
    scores.insert(String::from("Amarillo"), 50);

    // Ahora podemos acceder fácilmente a la puntuación usando la clave (nombre del equipo)
    let equipo = String::from("Azul");
    let puntuacion = scores.get(&equipo).copied().unwrap_or(0);

    println!("El equipo {equipo} tiene {puntuacion} puntos.");
}*/





