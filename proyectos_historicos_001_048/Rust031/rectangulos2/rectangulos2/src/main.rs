struct Rectangulo {
    ancho: u32,
    alto: u32,
}

impl Rectangulo {
    // Método de instancia: calcula el área
    fn crear_area(&self) -> u32 {
        self.ancho * self.alto
    }

    // Método de instancia: comprueba si un rectángulo puede contener a otro
    fn puede_contener(&self, otro: &Rectangulo) -> bool {
        self.ancho > otro.ancho && self.alto > otro.alto
    }
}

impl Rectangulo {
    // Método asociado: crea un nuevo rectángulo
    fn nuevo(ancho: u32, alto: u32) -> Rectangulo {
        Rectangulo { ancho, alto }
    }
}

fn main() {
    let grande = Rectangulo::nuevo(30, 50);
    let pequeno = Rectangulo::nuevo(10, 40);
    let muy_grande = Rectangulo::nuevo(60, 45);

    println!(
        "¿Puede 'grande' contener a 'pequeno'? {}",
        grande.puede_contener(&pequeno)
    );
    println!(
        "¿Puede 'grande' contener a 'muy_grande'? {}",
        grande.puede_contener(&muy_grande)
    );

    println!(
        "El area del rectangulo grande es de {} pixeles cuadrados.",
        grande.crear_area()
    );
}

/*fn main() {
    let saludo = String::from("Hola, mundo");

    println!("El contenido de la variable saludo es: {}", saludo);
}*/

/*struct Rectangulo {
    ancho: u32,
    alto: u32,
}

impl Rectangulo {
    // Método de instancia: calcula el área
    fn crear_area(&self) -> u32 {
        self.ancho * self.alto
    }

    // Método de instancia: comprueba si un rectángulo puede contener a otro
    fn puede_contener(&self, otro: &Rectangulo) -> bool {
        self.ancho > otro.ancho && self.alto > otro.alto
    }

    // Método asociado: crea un nuevo rectángulo
    fn nuevo(ancho: u32, alto: u32) -> Rectangulo {
        Rectangulo { ancho, alto }
    }
}

fn main() {
    let grande = Rectangulo::nuevo(30, 50);
    let pequeno = Rectangulo::nuevo(10, 40);
    let muy_grande = Rectangulo::nuevo(60, 45);

    println!(
        "¿Puede 'grande' contener a 'pequeno'? {}",
        grande.puede_contener(&pequeno)
    );
    println!(
        "¿Puede 'grande' contener a 'muy_grande'? {}",
        grande.puede_contener(&muy_grande)
    );

    println!(
        "El area del rectangulo grande es de {} pixeles cuadrados.",
        grande.crear_area()
    );
}*/
