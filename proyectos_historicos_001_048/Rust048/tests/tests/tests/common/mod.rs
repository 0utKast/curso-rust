// Este es un módulo común para los tests de integración.
//
// Las funciones definidas aquí pueden ser reutilizadas por múltiples
// archivos de tests de integración. Poner el código en `tests/common/mod.rs`
// evita que Cargo lo trate como un archivo de test independiente.

pub fn setup() {
    // Aquí iría el código de configuración para los tests, como crear
    // archivos, iniciar servicios, etc.
    println!("Ejecutando configuración común para un test de integración...");
}
