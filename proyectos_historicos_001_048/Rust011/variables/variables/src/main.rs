const DIAS_EN_SEMANA: u32 = 7;
const HORAS_EN_DIA: u32 = 24;
const HORAS_EN_SEMANA: u32 = DIAS_EN_SEMANA * HORAS_EN_DIA; // Cálculo constante en tiempo de compilación

fn main() {
    println!("Una semana tiene {} horas.", HORAS_EN_SEMANA);
}

/*fn main() {
    let x = 10; // Variable inmutable
    println!("x es inmutable: {}", x);

    let mut x = x + 5; // Ensombrecemos `x`, ahora es mutable
    println!("x ahora es mutable y vale: {}", x);

    x += 10; // Modificamos el valor de la nueva `x`
    println!("x después de la modificación: {}", x);
}*/

/*fn main() {
    let mut x = 5;
    println!("El valor de x es: {x}");
    x = 6;
    println!("El valor de x es: {x}");
}*/
