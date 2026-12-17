# Proyecto de Tutorial de Testing en Rust

Este proyecto es una aplicación de ejemplo creada para demostrar los conceptos fundamentales de testing en el lenguaje de programación Rust, basándose en el capítulo 11 del libro "The Rust Programming Language".

## Estructura del Proyecto

- `src/lib.rs`: Contiene el código de la biblioteca con varias funciones y estructuras, así como sus **tests unitarios** correspondientes en un módulo `#[cfg(test)]`.
- `tests/`: Contiene los **tests de integración**.
  - `integration_test.rs`: Un test de integración que prueba la API pública de la biblioteca.
  - `common/mod.rs`: Un módulo de utilidad compartido entre los tests de integración.

## Cómo Construir y Probar

Para interactuar con este proyecto, necesitarás tener Rust y Cargo instalados.

### 1. Construir el Proyecto

Para compilar el proyecto sin ejecutar los tests, puedes usar:

```bash
cargo build
```

### 2. Ejecutar Todos los Tests

Para ejecutar todos los tests (unitarios y de integración), usa:

```bash
cargo test
```

### 3. Ejecutar Tests Específicos

Puedes ejecutar tests cuyos nombres contengan una cadena específica. Por ejemplo, para ejecutar solo los tests relacionados con `add`:

```bash
cargo test add
```

Para ejecutar un test con su nombre exacto:

```bash
cargo test it_adds_two
```

### 4. Mostrar Salida de Tests Exitosos

Por defecto, `cargo test` solo muestra la salida (`println!`) de los tests que fallan. Para ver también la de los que pasan:

```bash
cargo test -- --show-output
```

### 5. Ejecutar Tests Ignorados

El proyecto contiene un test ignorado (`expensive_test`) que no se ejecuta por defecto. Para ejecutar solo los tests ignorados:

```bash
cargo test -- --ignored
```

Para incluir todos los tests, incluidos los ignorados:

```bash
cargo test -- --include-ignored
```

### 6. Ejecutar Tests de Integración Específicos

Para ejecutar los tests de un archivo de integración específico:

```bash
cargo test --test integration_test
```
