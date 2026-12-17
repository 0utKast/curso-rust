fn main() {
    // Para ilustrar el overflow, usaremos tipos de 8 bits (u8).
    // El máximo valor de u8 es 255.
    let a: u8 = 200;
    let b: u8 = 100;

    println!("a = {}, b = {}", a, b);

    // 1) wrapping_add
    //    Si hay overflow, 'envuelve' (wrap around) dentro del rango del tipo u8
    //    Es como una operación modular: (200 + 100) mod 256 = 44
    let wrapped_sum = a.wrapping_add(b);
    println!("1) wrapping_add => {}", wrapped_sum);

    // 2) checked_add
    //    Devuelve Some(resultado) si no hay overflow, o None si lo hay
    match a.checked_add(b) {
        Some(result) => println!("2) checked_add => {}", result),
        None => println!("2) checked_add => Overflow (None)"),
    }

    // 3) overflowing_add
    //    Devuelve una tupla (resultado, bool)
    //    donde bool indica si se produjo overflow
    let (overflow_result, did_overflow) = a.overflowing_add(b);
    println!(
        "3) overflowing_add => result: {}, did_overflow: {}",
        overflow_result, did_overflow
    );

    // 4) saturating_add
    //    Si hay overflow, toma el valor máximo del tipo (u8::MAX = 255)
    let saturated_sum = a.saturating_add(b);
    println!("4) saturating_add => {}", saturated_sum);
}

/*fn main() {
    // Mostrar rangos de tipos numéricos con signo y sin signo
    println!("Rango de i8: {} a {}", i8::MIN, i8::MAX);
    println!("Rango de u8: {} a {}", u8::MIN, u8::MAX);
    println!("Rango de i16: {} a {}", i16::MIN, i16::MAX);
    println!("Rango de u16: {} a {}", u16::MIN, u16::MAX);
    println!("Rango de i32: {} a {}", i32::MIN, i32::MAX);
    println!("Rango de u32: {} a {}", u32::MIN, u32::MAX);
    println!("Rango de i64: {} a {}", i64::MIN, i64::MAX);
    println!("Rango de u64: {} a {}", u64::MIN, u64::MAX);
    println!("Rango de i128: {} a {}", i128::MIN, i128::MAX);
    println!("Rango de u128: {} a {}", u128::MIN, u128::MAX);

    // Agregar arquitectura dependiente
    println!("Rango de isize: {} a {}", isize::MIN, isize::MAX);
    println!("Rango de usize: {} a {}", usize::MIN, usize::MAX);

    // Ejemplo de representación binaria en two's complement para cada tipo
    let num_i8: i8 = -5;
    println!("i8: Número: {}, Binario: {:08b}", num_i8, num_i8);

    let num_i16: i16 = -5;
    println!("i16: Número: {}, Binario: {:016b}", num_i16, num_i16);

    let num_i32: i32 = -5;
    println!("i32: Número: {}, Binario: {:032b}", num_i32, num_i32);

    let num_i64: i64 = -5;
    println!("i64: Número: {}, Binario: {:064b}", num_i64, num_i64);

    let num_i128: i128 = -5;
    println!("i128: Número: {}, Binario: {:0128b}", num_i128, num_i128);

    // Ejemplo con números positivos para comparación
    let num_u8: u8 = 5;
    println!("u8: Número: {}, Binario: {:08b}", num_u8, num_u8);

    let num_u16: u16 = 5;
    println!("u16: Número: {}, Binario: {:016b}", num_u16, num_u16);

    let num_u32: u32 = 5;
    println!("u32: Número: {}, Binario: {:032b}", num_u32, num_u32);

    let num_u64: u64 = 5;
    println!("u64: Número: {}, Binario: {:064b}", num_u64, num_u64);

    let num_u128: u128 = 5;
    println!("u128: Número: {}, Binario: {:0128b}", num_u128, num_u128);
}*/

/*fn main() {
    let adivina: u32 = "42".parse().expect("No es un número");
    println!("el valor de adivina es: {adivina}");
}*/
