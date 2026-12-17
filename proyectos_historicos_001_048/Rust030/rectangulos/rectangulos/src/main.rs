struct Rectángulo {
    ancho: u32,
    alto: u32,
}

impl Rectángulo {
    fn crear_area(&self) -> u32 {
        self.ancho * self.alto
    }

    fn puede_contener(&self, otro: &Rectángulo) -> bool {
        self.ancho > otro.ancho && self.alto > otro.alto
    }
}

fn main() {
    let grande = Rectángulo {
        ancho: 30,
        alto: 50,
    };
    let pequeño = Rectángulo {
        ancho: 10,
        alto: 40,
    };
    let demasiado_grande = Rectángulo {
        ancho: 60,
        alto: 45,
    };

    println!(
        "¿Puede 'grande' contener a 'pequeño'? {}",
        grande.puede_contener(&pequeño)
    );
    println!(
        "¿Puede 'grande' contener a 'demasiado_grande'? {}",
        grande.puede_contener(&demasiado_grande)
    );

    println!(
        "El área del rectángulo grande es de {} píxeles cuadrados.",
        grande.crear_area()
    );
}

/*struct Rectangulo {
    ancho: u32,
    alto: u32,
}

impl Rectangulo {
    fn crear_area(&self) -> u32 {
        self.ancho * self.alto
    }
}

fn main() {
    let rect1 = Rectangulo {
        ancho: 30,
        alto: 50,
    };

    println!(
        "El área del rectángulo es {} píxeles cuadrados.",
        rect1.crear_area()
    );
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
        crear_area(&rectangulo1)
    );
}

fn crear_area(rectangulo: &Rectangulo) -> u32 {
    rectangulo.ancho * rectangulo.alto
}*/

/*#[allow(dead_code)]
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
