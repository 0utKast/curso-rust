// Este es un test de integración. Se encuentra en el directorio `tests`
// y Cargo lo trata como un crate separado.

// Importamos el crate que queremos probar.
use rust_testing_tutorial;

// Declaramos el módulo `common` para poder usar sus funciones.
mod common;

#[test]
fn test_add_two_integration() {
    // Llamamos a la función de configuración del módulo común.
    common::setup();

    // Llamamos a una función pública de nuestra biblioteca.
    // Los tests de integración solo pueden acceder a la API pública del crate.
    assert_eq!(4, rust_testing_tutorial::add_two(2));
}
