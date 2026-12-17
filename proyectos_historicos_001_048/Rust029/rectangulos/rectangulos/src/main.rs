#[allow(dead_code)]
#[derive(Debug)]
struct Rectangulo {
    ancho: u32,
    alto: u32,
}

fn main() {
    let escala = 3;
    let rect1 = Rectangulo {
        ancho: dbg!(20 * escala), // Imprime la expresión y asigna el valor
        alto: 80,
    };

    dbg!(&rect1); // Imprime el valor completo del struct
}

/*#[derive(Debug)]
struct Rectangulo {
    ancho: u32,
    alto: u32,
}

fn main() {
    let rect1 = Rectangulo {
        ancho: 40,
        alto: 60,
    };

    println!("El rectángulo es: {:#?}", rect1);
}*/

/*#[derive(Debug)]
struct Rectangulo {
    ancho: u32,
    alto: u32,
}

fn main() {
    let rect1 = Rectangulo {
        ancho: 40,
        alto: 60,
    };

    println!("El rectángulo es: {:?}", rect1);
}*/

/*struct Rectangulo {
    ancho: u32,
    alto: u32,
}

fn main() {
    let rect1 = Rectangulo {
        ancho: 40,
        alto: 60,
    };

    println!("El rectángulo es {}", rect1);
}*/

/*struct Rectangulo {
    ancho: u32,
    alto: u32,
}

fn main() {
    let rectangulo1 = Rectangulo {
        ancho: 63,
        alto: 21,
    };

    println!(
        "El área del rectángulo es de {} píxeles cuadrados.",
        calcular_area(&rectangulo1)
    );
}

fn calcular_area(rectangulo: &Rectangulo) -> u32 {
    rectangulo.ancho * rectangulo.alto
}*/

/*fn main() {
    let rectangulo = (63, 21);

    println!(
        "El área del rectángulo es de {} píxeles cuadrados.",
        calcular_area(rectangulo)
    );
}

fn calcular_area(dimensiones: (u32, u32)) -> u32 {
    dimensiones.0 * dimensiones.1
}*/

/*fn main() {
    let ancho = 63;
    let alto = 21;

    println!(
        "El área del rectángulo es de {} píxeles cuadrados.",
        calcular_area(ancho, alto)
    );
}

fn calcular_area(ancho: u32, alto: u32) -> u32 {
    ancho * alto
}*/
