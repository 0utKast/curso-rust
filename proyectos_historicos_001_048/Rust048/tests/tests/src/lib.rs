// Este archivo contiene una colección de funciones y estructuras
// diseñadas para demostrar las capacidades de testing en Rust.
// Cada pieza de código tiene un propósito didáctico específico.

/// Representa un rectángulo con un ancho y un alto.
#[derive(Debug, PartialEq)]
pub struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    /// Crea una nueva instancia de `Rectangle`.
    pub fn new(width: u32, height: u32) -> Self {
        Rectangle { width, height }
    }

    /// Devuelve `true` si el rectángulo actual puede contener a otro.
    pub fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

/// Suma 2 al número que se le pasa como argumento.
pub fn add_two(a: i32) -> i32 {
    a + 2
}

/// Una estructura que garantiza que su valor está entre 1 y 100.
pub struct Guess {
    value: i32,
}

impl Guess {
    /// Crea una nueva instancia de `Guess`.
    /// Entra en pánico (panics) si el valor no está entre 1 y 100.
    pub fn new(value: i32) -> Guess {
        if value < 1 {
            panic!("El valor de Guess debe ser mayor o igual a 1, pero fue {}.", value);
        } else if value > 100 {
            panic!("El valor de Guess debe ser menor o igual a 100, but fue {}.", value);
        }
        Guess { value }
    }

    /// Devuelve el valor de Guess.
    pub fn value(&self) -> i32 {
        self.value
    }
}

/// Devuelve un saludo personalizado.
pub fn greeting(name: &str) -> String {
    format!("¡Hola, {}!", name)
}

/// Imprime un valor en la consola y devuelve 10.
pub fn prints_and_returns_10(a: i32) -> i32 {
    println!("He recibido el valor {}", a);
    10
}

/// Suma dos números. Esta es una función privada.
#[allow(dead_code)]
fn internal_adder(a: i32, b: i32) -> i32 {
    a + b
}


// ------------------- TESTS -------------------
// El módulo `tests` contiene los tests unitarios para el código anterior.
// El atributo `#[cfg(test)]` asegura que este módulo solo se compile
// cuando se ejecutan los tests con `cargo test`.

#[cfg(test)]
mod tests {
    // `use super::*;` importa todo del módulo padre (el código que estamos probando).
    use super::*;

    // --- Tests para Rectangle ---

    #[test]
    fn larger_can_hold_smaller() {
        let larger = Rectangle::new(8, 7);
        let smaller = Rectangle::new(5, 1);
        // `assert!` comprueba si una expresión es `true`.
        assert!(larger.can_hold(&smaller));
    }

    #[test]
    fn smaller_cannot_hold_larger() {
        let larger = Rectangle::new(8, 7);
        let smaller = Rectangle::new(5, 1);
        // `assert!` también funciona con `!`, que niega el resultado.
        assert!(!smaller.can_hold(&larger));
    }

    // --- Tests para add_two ---

    #[test]
    fn it_adds_two() {
        // `assert_eq!` comprueba si dos valores son iguales.
        assert_eq!(4, add_two(2));
    }

    #[test]
    fn it_adds_two_negative() {
        // `assert_ne!` comprueba si dos valores son diferentes.
        assert_ne!(5, add_two(2));
    }

    // --- Test para `greeting` con mensaje de error personalizado ---

    #[test]
    fn greeting_contains_name() {
        let result = greeting("Carol");
        // `assert!` puede llevar un mensaje de error personalizado.
        assert!(
            result.contains("Carol"),
            "El saludo no contenía el nombre, el valor fue `{}`",
            result
        );
    }

    // --- Tests para `Guess` que comprueban panics ---

    #[test]
    #[should_panic]
    fn greater_than_100() {
        // Este test pasa si el código dentro de él entra en pánico.
        Guess::new(200);
    }

    #[test]
    #[should_panic(expected = "menor o igual a 100")]
    fn greater_than_100_with_expected_message() {
        // Este test es más preciso: pasa solo si el mensaje del pánico
        // contiene el texto esperado.
        Guess::new(205);
    }

    // --- Test que devuelve un `Result` ---

    #[test]
    fn it_works_with_result() -> Result<(), String> {
        if add_two(2) == 4 {
            // Si el test va bien, devolvemos `Ok`.
            Ok(())
        } else {
            // Si falla, devolvemos `Err` con un mensaje.
            Err(String::from("dos más dos no es cuatro"))
        }
    }

    // --- Test para una función privada ---

    #[test]
    fn internal() {
        // Podemos probar funciones privadas directamente desde el módulo de tests.
        assert_eq!(4, internal_adder(2, 2));
    }
    
    // --- Test para `prints_and_returns_10` ---
    
    #[test]
    fn this_test_will_pass() {
        let value = prints_and_returns_10(4);
        assert_eq!(10, value);
    }

    // --- Test ignorado ---

    #[test]
    #[ignore]
    fn expensive_test() {
        // Este test es muy lento y no queremos ejecutarlo siempre.
        // Se puede ejecutar con `cargo test -- --ignored`.
        // (Simulamos un código lento)
    }

    // --- Test para Guess que comprueba el valor ---
    #[test]
    fn guess_holds_value() {
        let guess = Guess::new(42);
        assert_eq!(42, guess.value());
    }
}