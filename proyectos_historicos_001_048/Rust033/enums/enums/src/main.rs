fn main() {
    let x: u8 = 8;
    let y: Option<u8> = Some(5);

    // Usamos match para extraer el valor de y
    let suma = match y {
        Some(valor_y) => x + valor_y,
        None => x, // Si no hay valor en y, simplemente usamos x
    };

    println!("El resultado de la suma es: {}", suma);
}

/*fn main() {
    let x: u8 = 8;
    let y: Option<u8> = Some(5);

    let suma = x + y;
}*/

/*fn main() {
    // Instanciamos algunos Option
    let numero = Some(10);
    let letra = Some('z');
    let sin_valor: Option<f64> = None;

    // Usamos match para trabajar con 'numero'
    match numero {
        Some(valor) => println!("El número es: {}", valor),
        None => println!("No hay ningún número disponible"),
    }

    // Usamos 'if let' para trabajar con 'letra'
    if let Some(c) = letra {
        println!("La letra es: {}", c);
    } else {
        println!("No hay ninguna letra disponible");
    }

    // Usamos un método de Option para trabajar con 'sin_valor'
    if sin_valor.is_none() {
        println!("No hay valor numérico disponible en sin_valor");
    }

    // Transformar un Option usando 'map'
    let doble = numero.map(|n| n * 2);
    println!("El doble del número es: {:?}", doble); // Imprime Some(20)
}*/

/*fn main() {
    let numero = Some(7);

    match numero {
        Some(valor) => println!("Tenemos un valor: {}", valor),
        None => println!("No hay valor disponible"),
    }
}*/

/*fn main() {
    let x: u8 = 8;
    let y: Option<u8> = Some(5);

    let suma = x + y;
}*/

/*fn main() {
    // Instanciamos algunos Option
    let numero = Some(10);
    let letra = Some('z');
    let sin_valor: Option<f64> = None;

    // Usamos match para trabajar con 'numero'
    match numero {
        Some(valor) => println!("El número es: {}", valor),
        None => println!("No hay ningún número disponible"),
    }

    // Usamos 'if let' para trabajar con 'letra'
    if let Some(c) = letra {
        println!("La letra es: {}", c);
    } else {
        println!("No hay ninguna letra disponible");
    }

    // Usamos un método de Option para trabajar con 'sin_valor'
    if sin_valor.is_none() {
        println!("No hay valor numérico disponible en sin_valor");
    }

    // Transformar un Option usando 'map'
    let doble = numero.map(|n| n * 2);
    println!("El doble del número es: {:?}", doble); // Imprime Some(20)
}*/

/*enum Option<T> {
    None,
    Some(T),
}*/

/*enum Mensaje {
    Salir,
    Mover { x: i32, y: i32 },
    Escribir(String),
    CambiarColor(u8, u8, u8),
}

impl Mensaje {
    fn llamar(&self) {
        match self {
            Mensaje::Salir => println!("Saliendo..."),
            Mensaje::Mover { x, y } => println!("Moviéndose a la posición ({}, {})", x, y),
            Mensaje::Escribir(texto) => println!("Escribiendo: {}", texto),
            Mensaje::CambiarColor(r, g, b) => {
                println!("Cambiando color a RGB({}, {}, {})", r, g, b)
            }
        }
    }
}

impl Mensaje {
    fn ha_salido(&self) -> bool {
        matches!(self, Mensaje::Salir)
    }
}

fn main() {
    let mensajes = vec![
        Mensaje::Salir,
        Mensaje::Mover { x: 10, y: 20 },
        Mensaje::Escribir(String::from("Hola desde Rust!")),
        Mensaje::CambiarColor(255, 0, 0),
    ];

    for m in mensajes {
        m.llamar();
    }

    let m = Mensaje::Salir;
    println!("¿Ha salido?: {}", m.ha_salido()); // true
}*/

/*enum Mensaje {
    Salir,
    Mover { x: i32, y: i32 },
    Escribir(String),
    CambiarColor(u8, u8, u8),
}

impl Mensaje {
    fn llamar(&self) {
        match self {
            Mensaje::Salir => println!("Saliendo..."),
            Mensaje::Mover { x, y } => println!("Moviéndose a la posición ({}, {})", x, y),
            Mensaje::Escribir(texto) => println!("Escribiendo: {}", texto),
            Mensaje::CambiarColor(r, g, b) => println!("Cambiando color a RGB({}, {}, {})", r, g, b),
        }
    }
}



fn main() {
    let mensajes = vec![
        Mensaje::Salir,
        Mensaje::Mover { x: 10, y: 20 },
        Mensaje::Escribir(String::from("Hola desde Rust!")),
        Mensaje::CambiarColor(255, 0, 0),
    ];


    for m in mensajes {
        m.llamar();
    }


}*/

/*enum Mensaje {
    Salir,
    Mover { x: i32, y: i32 },
    Escribir(String),
    CambiarColor(u8, u8, u8),
}

impl Mensaje {
    fn llamar(&self) {
        match self {
            Mensaje::Salir => println!("Saliendo..."),
            Mensaje::Mover { x, y } => println!("Moviéndose a la posición ({}, {})", x, y),
            Mensaje::Escribir(texto) => println!("Escribiendo: {}", texto),
            Mensaje::CambiarColor(r, g, b) => println!("Cambiando color a RGB({}, {}, {})", r, g, b),
        }
    }
}

impl Mensaje {
    fn ha_salido(&self) -> bool {
        matches!(self, Mensaje::Salir)
    }
}

fn main() {
    let mensajes = vec![
        Mensaje::Salir,
        Mensaje::Mover { x: 10, y: 20 },
        Mensaje::Escribir(String::from("Hola desde Rust!")),
        Mensaje::CambiarColor(255, 0, 0),
    ];


    for m in mensajes {
        m.llamar();
    }

    let m = Mensaje::Salir;
println!("¿Ha salido?: {}", m.ha_salido()); // true
}*/

/*enum Ejemplo {
    Variante1,
    Variante2(i32),
    Variante3 { x: f64, y: f64 },
}*/

/*enum Mensaje {
    Salir,
    Mover { x: i32, y: i32 },
    Escribir(String),
    CambiarColor(u8, u8, u8),
}*/

/*enum Color {
    Rojo,
    Verde,
    Azul(u8, u8, u8), // componente RGB
}*/

/*enum Pedido {
    Enviado(String),
    Pendiente(String),
}


let pedido1 = Pedido::Enviado(String::from("A123"));
let pedido2 = Pedido::Pendiente(String::from("B456"));*/

/*enum PedidoEstado {
    Enviado,
    Pendiente,
}


struct Pedido {
    estado: PedidoEstado,
    numero: String,
}


let pedido1 = Pedido {
    estado: PedidoEstado::Enviado,
    numero: String::from("A123"),
};


let pedido2 = Pedido {
    estado: PedidoEstado::Pendiente,
    numero: String::from("B456"),
};*/

/*enum PedidoEstado {
    Enviado,
    Pendiente,
}

fn main() {
    let pedido1 = PedidoEstado::Enviado;
    let pedido2 = PedidoEstado::Pendiente;

    procesar(pedido1);
    procesar(pedido2);

    procesar(PedidoEstado::Enviado);
    procesar(PedidoEstado::Pendiente);
}



fn procesar(estado: PedidoEstado) {
    match estado {
        PedidoEstado::Enviado => println!("Ya fue enviado."),
        PedidoEstado::Pendiente => println!("Aún no se ha enviado."),
    }
}*/
