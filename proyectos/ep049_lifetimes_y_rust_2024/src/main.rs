use ep049_lifetimes_y_rust_2024::{
    Extracto, el_mas_largo, el_mas_largo_con_anuncio, elegir_principal, es_error_critico_rust2024,
    filtrar_errores_zero_copy, filtrar_palabras_largas, mensaje_estatico, parsear_log_zero_copy,
    primera_palabra,
};

fn main() {
    println!("==================================================================");
    println!("EPISODIO 049 — LIFETIMES EN PROFUNDIDAD Y RUST 2024 EDITION");
    println!("==================================================================");

    // 1. Contrato de lifetimes explícito
    let texto_largo = String::from("El verificador de prestamos protege la memoria");
    {
        let texto_corto = String::from("C++ deja punteros colgantes");
        let ganador = el_mas_largo(texto_largo.as_str(), texto_corto.as_str());
        println!("[1] el_mas_largo -> \"{ganador}\"");
    }

    // 2. Elisión y múltiples lifetimes
    let frase = "Rust 2024 Edition";
    println!("[2] primera_palabra -> \"{}\"", primera_palabra(frase));

    let principal = String::from("Dato que sobrevive");
    let res = {
        let temporal = String::from("Etiqueta efimera");
        elegir_principal(&principal, &temporal)
    };
    println!("[3] elegir_principal (lifetimes independientes) -> \"{res}\"");

    // 3. Struct con referencia y 'static
    let linea = String::from("WARN: memoria casi llena");
    let ex = Extracto { linea: &linea };
    println!("[4] Extracto::nivel_o_defecto -> \"{}\"", ex.nivel_o_defecto());
    println!("[5] mensaje_estatico -> \"{}\"", mensaje_estatico());

    // 4. Combinando Genéricos + Trait Bounds + Lifetimes
    let (mayor, aviso) = el_mas_largo_con_anuncio("Cargo", "Rustc 2024", 49);
    println!("[6] {aviso} | mayor=\"{mayor}\"");

    // 5. Rust 2024 RPIT `use<'a>`
    let corpus = "uno rust cuatro lifetime borrow";
    let largas: Vec<&str> = {
        let sep_temporal = String::from("::");
        filtrar_palabras_largas(corpus, &sep_temporal, 5).collect()
    };
    println!("[7] Rust 2024 RPIT use<'a> -> {largas:?}");

    // 6. Demo del Desafío 049 (Zero-Copy Log Parser)
    println!("\n--- DESAFIO 049: PARSER ZERO-COPY DE LOGS ---");
    let lote = "\
[2026-12-17T05:00:01Z] INFO kernel: inicializacion completada
[2026-12-17T05:00:02Z] ERROR borrow_checker: referencia invalida detectada en compilacion
linea corrupta sin formato
[2026-12-17T05:00:05Z] ERROR ffi_bridge: puntero nulo bloqueado antes de cruzar a C";

    if let Some(primero) = parsear_log_zero_copy(lote.lines().next().unwrap_or("")) {
        println!("[8] Primer registro parseado sin heap: {primero:?}");
    }

    let errores = {
        let filtro_temporal = String::from("ERROR");
        filtrar_errores_zero_copy(lote, &filtro_temporal)
    };
    println!("[9] Errores filtrados ({}):", errores.len());
    for err in errores {
        println!("    - [{}] ({}) -> {}", err.timestamp, err.modulo, err.mensaje);
    }

    let critico = lote.lines().nth(1).unwrap_or("");
    println!(
        "[10] Rust 2024 let-chains es_error_critico_rust2024 -> {}",
        es_error_critico_rust2024(critico)
    );
}
