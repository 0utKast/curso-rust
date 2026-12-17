# Tutorial de Testing en Rust: Una Guía Práctica

¡Bienvenido a este tutorial de testing en Rust! A través de ejemplos prácticos contenidos en este mismo proyecto, exploraremos las herramientas que Rust nos ofrece para asegurar que nuestro código funciona como esperamos.

## 1. La Anatomía de un Test

Un test en Rust es una función anotada con el atributo `#[test]`. Su propósito es verificar que una pieza de código no-test se comporta de la manera esperada.

Observa la función `it_adds_two` en `src/lib.rs`:

```rust
#[test]
fn it_adds_two() {
    // assert_eq! comprueba si dos valores son iguales.
    assert_eq!(4, add_two(2));
}
```

- `#[test]`: Este atributo le dice a Rust que esta es una función de test.
- `assert_eq!(a, b)`: Esta macro es una de las más comunes. Falla el test si `a` no es igual a `b`. Rust también nos da `assert_ne!` (para desigualdad) y `assert!` (para comprobar si un booleano es `true`).

## 2. Comprobando Fallos con `should_panic`

A veces, el comportamiento correcto es que el código entre en pánico (panic). Podemos testear esto con el atributo `#[should_panic]`.

Nuestra estructura `Guess` en `src/lib.rs` debe entrar en pánico si se crea con un valor fuera del rango 1-100. El siguiente test lo comprueba:

```rust
#[test]
#[should_panic]
fn greater_than_100() {
    Guess::new(200);
}
```

Este test pasará solo si la llamada a `Guess::new(200)` provoca un panic. 

Para ser más específicos, podemos incluso comprobar el mensaje del panic:

```rust
#[test]
#[should_panic(expected = "menor o igual a 100")]
fn greater_than_100_with_expected_message() {
    Guess::new(205);
}
```

Este test solo pasará si el pánico ocurre Y el mensaje de error contiene la cadena "menor o igual a 100".

## 3. Usando `Result<T, E>` en los Tests

En lugar de provocar un pánico, un test puede devolver un `Result`. Esto es útil para tests que pueden fallar de una manera más controlada.

```rust
#[test]
fn it_works_with_result() -> Result<(), String> {
    if add_two(2) == 4 {
        Ok(())
    } else {
        Err(String::from("dos más dos no es cuatro"))
    }
}
```

Si el test devuelve `Ok(())`, pasa. Si devuelve `Err(...)`, falla.

## 4. Controlando la Ejecución de los Tests

Cargo nos da varias opciones para ejecutar los tests.

- **Ejecutar todos los tests**: `cargo test`
- **Ejecutar un subconjunto**: `cargo test add` (ejecuta tests con "add" en el nombre).
- **Mostrar la salida de `println!`**: `cargo test -- --show-output`. Por defecto, la salida solo se muestra en los tests que fallan. En nuestro proyecto, el test `this_test_will_pass` tiene un `println!` que puedes ver con este comando.
- **Ignorar tests**: A veces un test es muy lento. Podemos añadirle el atributo `#[ignore]` para que no se ejecute por defecto.

  ```rust
  #[test]
  #[ignore]
  fn expensive_test() { /* ... */ }
  ```

  Puedes ejecutar solo los tests ignorados con `cargo test -- --ignored`.

## 5. Organización de los Tests: Unitarios vs. Integración

La comunidad de Rust distingue principalmente entre dos tipos de tests.

### Tests Unitarios

- **Ubicación**: En el mismo archivo que el código que prueban, dentro de un módulo `mod tests` anotado con `#[cfg(test)]`.
- **Propósito**: Probar una pequeña pieza de funcionalidad (una "unidad") de forma aislada.
- **Acceso**: Pueden probar funciones privadas. En `src/lib.rs`, el test `internal()` prueba la función privada `internal_adder`.

  ```rust
  #[cfg(test)]
  mod tests {
      use super::*;

      #[test]
      fn internal() {
          assert_eq!(4, internal_adder(2, 2));
      }
  }
  ```

### Tests de Integración

- **Ubicación**: En el directorio `tests` en la raíz del proyecto. Cada archivo es un crate independiente.
- **Propósito**: Probar cómo varias partes de la biblioteca funcionan juntas. Solo pueden usar la API pública del crate, de la misma manera que lo haría un consumidor externo.
- **Ejemplo**: Nuestro archivo `tests/integration_test.rs` es un test de integración. Nota cómo necesita importar el crate (`use rust_testing_tutorial;`) al principio.

  ```rust
  // tests/integration_test.rs
  use rust_testing_tutorial;
  mod common;

  #[test]
  fn test_add_two_integration() {
      common::setup();
      assert_eq!(4, rust_testing_tutorial::add_two(2));
  }
  ```

- **Módulos Comunes**: Si necesitas compartir código entre tests de integración, crea un subdirectorio como `tests/common` con un archivo `mod.rs`. Esto evita que Cargo lo compile como un test independiente. Luego, puedes importarlo en tus tests con `mod common;`.

## Conclusión

Este tutorial ha cubierto los aspectos fundamentales del sistema de testing de Rust. Te animamos a que explores el código de este proyecto, ejecutes los comandos de test que se muestran en el `README.md` y modifiques los tests y el código para ver cómo cambian los resultados. ¡Feliz testing!
