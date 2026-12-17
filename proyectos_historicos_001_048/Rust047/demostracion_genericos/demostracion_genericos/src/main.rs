use std::fmt::Display;

// 1. TRAITS: DEFINIENDO COMPORTAMIENTO COMPARTIDO
//
// Inspirado en la sección "Traits: Defining Shared Behavior" del PDF.
// Definimos un trait `Resumible` que exige un método `resumir`.
// Cualquier tipo que implemente este trait debe proporcionar una implementación
// para `resumir`.
pub trait Resumible {
    fn resumir(&self) -> String;
}

// 2. STRUCTS GENÉRICAS
//
// Inspirado en la sección "In Struct Definitions" del PDF.
// `Contenedor` es una struct genérica que puede contener un dato de cualquier tipo `T`.
struct Contenedor<T> {
    contenido: T,
}

// 3. IMPLEMENTACIÓN DE MÉTODOS GENÉRICOS
//
// Inspirado en la sección "In Method Definitions" del PDF.
// Implementamos un método `new` para cualquier tipo de `Contenedor<T>`.
impl<T> Contenedor<T> {
    fn new(contenido: T) -> Self {
        Self { contenido }
    }
}

// 4. IMPLEMENTACIÓN CONDICIONAL CON TRAIT BOUNDS
//
// Inspirado en "Using Trait Bounds to Conditionally Implement Methods".
// Este bloque `impl` solo se aplica a `Contenedor<T>` si el tipo `T`
// implementa los traits `Display` (para poder ser impreso con {}) y `Resumible`.
impl<T: Display + Resumible> Contenedor<T> {
    fn imprimir_contenido_resumido(&self) {
        println!("Contenido del contenedor (resumido): {}", self.contenido.resumir());
        println!("Contenido del contenedor (completo): {}", self.contenido);
    }
}

// --- Tipos de ejemplo para la demostración ---

// Struct `Libro`
#[derive(Debug)]
struct Libro {
    titulo: String,
    autor: String,
}

// Implementamos `Display` para `Libro` para poder imprimirlo directamente.
impl Display for Libro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} por {}", self.titulo, self.autor)
    }
}

// Implementamos nuestro trait `Resumible` para `Libro`.
impl Resumible for Libro {
    fn resumir(&self) -> String {
        format!("'{}' es un libro de {}.", self.titulo, self.autor)
    }
}

// Struct `Pelicula`
struct Pelicula {
    titulo: String,
    director: String,
}

// Implementamos `Display` para `Pelicula`.
impl Display for Pelicula {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} dirigida por {}", self.titulo, self.director)
    }
}

// Implementamos nuestro trait `Resumible` para `Pelicula`.
impl Resumible for Pelicula {
    fn resumir(&self) -> String {
        format!("'{}' es una película de {}.", self.titulo, self.director)
    }
}

// 5. FUNCIONES GENÉRICAS CON TRAIT BOUNDS
//
// Inspirado en "Traits as Parameters" y "Trait Bound Syntax".
// Esta función acepta cualquier tipo `T` que implemente el trait `Resumible`.
// La sintaxis `item: &T` donde `T: Resumible` es la forma larga y clara.
fn notificar<T: Resumible>(item: &T) {
    println!("¡Última hora! {}", item.resumir());
}

// --- Función principal donde se ejecuta el código ---

fn main() {
    // Creamos instancias de nuestros tipos.
    let libro = Libro {
        titulo: "El Señor de los Anillos".to_string(),
        autor: "J.R.R. Tolkien".to_string(),
    };

    let pelicula = Pelicula {
        titulo: "Origen".to_string(),
        director: "Christopher Nolan".to_string(),
    };

    // Usamos nuestra función genérica `notificar` con diferentes tipos.
    println!("--- Demostración de Función Genérica ---");
    notificar(&libro);
    notificar(&pelicula);
    println!();

    // Creamos contenedores para nuestros tipos.
    let contenedor_libro = Contenedor::new(libro);
    let contenedor_pelicula = Contenedor::new(pelicula);

    // Usamos el método de implementación condicional.
    println!("--- Demostración de Struct y Métodos Genéricos/Condicionales ---");
    contenedor_libro.imprimir_contenido_resumido();
    println!();
    contenedor_pelicula.imprimir_contenido_resumido();
    println!();

    // Este código no compilaría, porque i32 no implementa `Resumible` ni `Display`.
    // let contenedor_numero = Contenedor::new(42);
    // contenedor_numero.imprimir_contenido_resumido();
}
