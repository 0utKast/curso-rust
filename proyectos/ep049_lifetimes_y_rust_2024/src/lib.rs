//! Episodio 049 — Lifetimes en Profundidad y Novedades de Rust 2024 Edition.
//!
//! Cierre oficial del Capítulo 10 (Sección 10.3) de *The Rust Programming Language, 3rd Ed.*
//! enriquecido con *Programming Rust, 3rd Ed.* y contraste directo con punteros/referencias en C++.

use std::fmt::Display;

/// Devuelve el slice más largo entre `a` y `b`.
///
/// En C++ devolver `const char*` o `std::string_view` desde una función sin rastrear
/// cuál de los dos argumentos puede morir antes abre la puerta a *dangling pointers*
/// (comportamiento indefinido en ejecución).
///
/// En Rust, la anotación `'a` establece un **contrato en tiempo de compilación**:
/// la referencia devuelta vivirá, como máximo, lo que viva la más corta de `a` y `b`.
pub fn el_mas_largo<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

/// Ejemplo de la **Regla de Elisión 1 y 2**:
/// 1 parámetro de entrada por referencia -> su lifetime se asigna al retorno automáticamente.
/// No hace falta escribir `fn primera_palabra<'a>(s: &'a str) -> &'a str`.
pub fn primera_palabra(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s
}

/// Ejemplo de **lifetimes independientes**:
/// aquí el retorno solo depende de `'a`, por lo que `etiqueta_temporal` (con su propio
/// lifetime elidido) puede destruirse antes sin afectar a la referencia devuelta.
pub fn elegir_principal<'a>(principal: &'a str, etiqueta_temporal: &str) -> &'a str {
    let _ = etiqueta_temporal.len();
    principal
}

/// Struct que **presta** datos en lugar de poseerlos (*zero-copy*):
/// una instancia de `Extracto<'a>` no puede sobrevivir al texto original al que apunta.
#[derive(Debug, PartialEq, Eq)]
pub struct Extracto<'a> {
    pub linea: &'a str,
}

impl<'a> Extracto<'a> {
    /// Regla de Elisión 3: si hay `&self`, su lifetime `'a` se propaga por defecto a la salida.
    pub fn nivel_o_defecto(&self) -> &str {
        self.linea.split(':').next().unwrap_or("INFO")
    }

    /// Cuando el retorno depende explícitamente del argumento y no de `self`,
    /// conviene anotar ambos o el contrato deseado.
    pub fn anunciar_y_devolver<'b>(&self, aviso: &'b str) -> &'b str {
        let _ = self.linea;
        aviso
    }
}

/// Combina genéricos, *trait bounds* (visto en el Ep. 047) y lifetimes (Ep. 049).
pub fn el_mas_largo_con_anuncio<'a, T>(a: &'a str, b: &'a str, anuncio: T) -> (&'a str, String)
where
    T: Display,
{
    let resumen = format!("Aviso: {anuncio}");
    let ganador = if a.len() >= b.len() { a } else { b };
    (ganador, resumen)
}

/// Referencia `'static`: vive durante toda la ejecución del binario (almacenada en `.rodata`).
pub fn mensaje_estatico() -> &'static str {
    "Contrato garantizado durante toda la vida del programa ('static)"
}

/// **Novedad Rust 2024 Edition (RPIT Lifetime Capture `use<...>`):**
///
/// En Rust 2024, las funciones que devuelven `impl Trait` capturan por defecto todos los
/// lifetimes de entrada. Cuando queremos indicar explícitamente que el iterador devuelto
/// SOLO toma prestado `'a` (`texto`) y NO el lifetime de `prefijo_ignorado`, usamos `use<'a>`.
pub fn filtrar_palabras_largas<'a>(
    texto: &'a str,
    prefijo_ignorado: &str,
    min_len: usize,
) -> impl Iterator<Item = &'a str> + use<'a> {
    let min_real = min_len.max(prefijo_ignorado.len().min(1));
    texto
        .split_whitespace()
        .filter(move |w| w.len() >= min_real)
}

/// **Novedad Rust 2024 Edition (`if let` chains):**
///
/// En Rust 2024 podemos encadenar múltiples `let` con condiciones booleanas mediante `&&`
/// dentro de un único `if`, evitando la pirámide de `if let` anidados.
pub fn es_error_critico_rust2024(linea: &str) -> bool {
    if let Some(reg) = parsear_log_zero_copy(linea)
        && reg.nivel.eq_ignore_ascii_case("ERROR")
        && reg.modulo == "borrow_checker"
    {
        return true;
    }
    false
}

// ============================================================================
// SOLUCIÓN DEL DESAFÍO 049: Parser Zero-Copy de Logs Estructurados
// ============================================================================

/// Registro de log completamente *zero-copy* (cero asignaciones `String` en heap).
/// Todas sus partes son slices `&'a str` prestados directamente de la línea original.
#[derive(Debug, PartialEq, Eq)]
pub struct RegistroLog<'a> {
    pub timestamp: &'a str,
    pub nivel: &'a str,
    pub modulo: &'a str,
    pub mensaje: &'a str,
}

/// Parsea una línea con formato `[TIMESTAMP] NIVEL modulo: mensaje` sin reservar memoria en heap.
///
/// Ejemplos válidos:
/// `[2026-12-17T05:00:00Z] ERROR borrow_checker: vida util insuficiente`
pub fn parsear_log_zero_copy<'a>(linea: &'a str) -> Option<RegistroLog<'a>> {
    let sin_corchete = linea.trim().strip_prefix('[')?;
    let (timestamp, resto) = sin_corchete.split_once(']')?;
    let resto = resto.trim_start();

    let (nivel, tras_nivel) = resto.split_once(' ')?;
    let (modulo, mensaje) = tras_nivel.trim_start().split_once(':')?;

    let timestamp = timestamp.trim();
    let nivel = nivel.trim();
    let modulo = modulo.trim();
    let mensaje = mensaje.trim();

    if timestamp.is_empty() || nivel.is_empty() || modulo.is_empty() || mensaje.is_empty() {
        return None;
    }

    Some(RegistroLog {
        timestamp,
        nivel,
        modulo,
        mensaje,
    })
}

/// Devuelve todas las líneas válidas de un lote de logs filtrando por nivel (ej. `"ERROR"`),
/// capturando solo el lifetime `'a` del texto fuente (el lifetime de `nivel_objetivo` queda elidido).
pub fn filtrar_errores_zero_copy<'a>(
    logs_crudos: &'a str,
    nivel_objetivo: &str,
) -> Vec<RegistroLog<'a>> {
    logs_crudos
        .lines()
        .filter_map(parsear_log_zero_copy)
        .filter(|reg| reg.nivel.eq_ignore_ascii_case(nivel_objetivo))
        .collect()
}
