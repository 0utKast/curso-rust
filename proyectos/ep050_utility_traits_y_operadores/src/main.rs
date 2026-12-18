use std::collections::HashMap;

use ep050_utility_traits_y_operadores::{
    GuardiaRecurso, PuertoRed, ResumenTecnico, TextoSeguro, Vec2D, buscar_alias, contar_palabras,
    integrar_movimiento, longitud_sin_espacios,
};

fn main() {
    println!("=== EPISODIO 50: UTILITY TRAITS Y OPERADORES std::ops ===");

    // [1] Blanket implementation: Vec2D hereda `ResumenTecnico` automáticamente
    let origen = Vec2D::new(3.0, 4.0);
    println!("[1] Blanket ResumenTecnico -> {}", origen.ficha_tecnica());

    // [2] Drop determinista y liberación anticipada con std::mem::drop
    let temporal = GuardiaRecurso::adquirir("socket_ep050");
    println!("[2] Recurso activo: {} (activo={})", temporal.nombre, temporal.activo);
    drop(temporal);
    let _guardia_ambito = GuardiaRecurso::adquirir("archivo_log");

    // [3] Deref y Deref Coercion
    let texto = TextoSeguro::nuevo("Rust 2024 sin punteros nulos");
    println!(
        "[3] Deref &TextoSeguro -> len={} | sin_espacios={}",
        texto.len(),
        longitud_sin_espacios(&texto)
    );

    // [4] From / Into y TryFrom / TryInto
    let p_http: PuertoRed = 8080_u16.into();
    let p_valido = PuertoRed::try_from(443_u32);
    let p_invalido = PuertoRed::try_from(70_000_u32);
    println!(
        "[4] From u16={} | TryFrom(443)={:?} | TryFrom(70000)={:?}",
        p_http.puerto(),
        p_valido,
        p_invalido
    );

    // [5] AsRef<str> y Borrow<str>
    let palabras_str = contar_palabras("cero copias con AsRef");
    let palabras_guard = contar_palabras(&texto);
    let mut servicios = HashMap::new();
    servicios.insert(String::from("api"), 8443);
    println!(
        "[5] AsRef contar_palabras=({}, {}) | Borrow buscar_alias('api')={:?}",
        palabras_str,
        palabras_guard,
        buscar_alias(&servicios, "api")
    );

    println!("\n--- DESAFIO 050: VECTOR 2D Y OPERADORES std::ops ---");
    let mut pos = Vec2D::new(1.5, 2.0);
    let vel = Vec2D::new(3.0, -0.5);
    println!("[6] pos + vel = {} | 2.0 * vel = {}", pos + vel, 2.0 * vel);
    pos += -vel;
    println!("[7] Tras pos += -vel -> {} | x={} y={}", pos, pos[0], pos[1]);
    println!(
        "[8] Magnitud={:.2} | Producto punto={:.2}",
        origen.magnitud(),
        origen.producto_punto(vel)
    );

    let parseado = Vec2D::try_from(" 10.5 , -4.25 ");
    println!("[9] TryFrom<&str> -> {:?}", parseado);

    let siguiente = integrar_movimiento((0.0, 0.0), (12.0, -3.0), 0.5);
    println!("[10] integrar_movimiento((0,0), (12,-3), 0.5) -> {siguiente}");
}
