struct Ejemplo {
    dato: String,
}

// Implementamos explícitamente Drop para mostrar su funcionamiento
impl Drop for Ejemplo {
    fn drop(&mut self) {
        println!("Liberando Ejemplo con dato: '{}'", self.dato);
    }
}

fn main() {
    {
        let v = vec![1, 2, 3];
        println!("Vector creado: {:?}", v);
        // Uso normal del vector
    } // Aquí 'v' se libera automáticamente

    // Ejemplo adicional para ilustrar explícitamente el trait Drop
    {
        let instancia = Ejemplo { dato: String::from("Hola Rust") };
        println!("Instancia creada con dato: '{}'", instancia.dato);
        // Uso normal de instancia
    } // Aquí 'instancia' se libera automáticamente y se llama a drop
}


























/*// Definición del enum para diferentes tipos de datos
enum Celda {
    Int(i32),
    Float(f64),
    Texto(String),
}

fn main() {
    // Vector con diferentes tipos de datos usando enum
    let fila = vec![
        Celda::Int(3),
        Celda::Texto(String::from("azul")),
        Celda::Float(10.12),
    ];

    // Iteración usando match para manejar cada tipo de dato
    for celda in &fila {
        match celda {
            Celda::Int(valor) => println!("Celda de tipo entero con valor: {}", valor),
            Celda::Float(valor) => println!("Celda de tipo decimal con valor: {}", valor),
            Celda::Texto(valor) => println!("Celda de tipo texto con valor: {}", valor),
        }
    }
}*/





























/*fn main() {
    // Ejemplo 1: Iteración con referencias inmutables
    let v = vec![100, 32, 57];
    println!("Iterando con referencias inmutables:");
    for val in &v {
        println!("Valor: {}", val);
    }

    // Ejemplo 2: Iteración con referencias mutables para modificar elementos
    let mut v_mut = vec![100, 32, 57];
    println!("\nIterando con referencias mutables para modificar valores:");
    for val in &mut v_mut {
        *val += 10; // Modificamos cada valor usando desreferencia
    }
    println!("Vector modificado después del bucle: {:?}", v_mut);

    // Ejemplo adicional mostrando error al intentar modificar la longitud del vector durante la iteración
    
    /*for val in &v_mut {
        v_mut.push(1); // Esto causaría un error
        println!("{}", val);
    }*/
    
}*/
































/*fn main() {
    let mut v = vec![1, 2, 3, 4, 5];

    // Ejemplo que causa error (comentado para que compile el resto)
    
    /*let primer = &v[0];   // Referencia inmutable al primer elemento
    v.push(6); // Error: intento de modificar mientras existe una referencia inmutable activa
    println!("El primer elemento es: {}", primer);*/
    

    // Forma correcta: usar primero la referencia inmutable y luego modificar
    let primer_correcto = &v[0]; // Obtenemos referencia inmutable
    println!("Referencia válida antes del cambio: {}", primer_correcto);

    // Ahora ya no usamos 'primer_correcto', así que podemos modificar el vector
    v.push(6);
    println!("Vector modificado con éxito: {:?}", v);

    // Alternativa: obtener el valor por copia en vez de una referencia
    let primer_valor = v[0]; // Obtenemos una copia del primer valor (i32 implementa Copy)
    v.push(7);  // Modificamos sin problemas, pues no hay referencias activas
    println!("El valor copiado del primer elemento es: {}", primer_valor);
    println!("Vector modificado nuevamente: {:?}", v);
}*/














/*fn main() {
    // Ejemplo de acceso directo por índice
    let v = vec![10, 20, 30];
    let segundo = v[1];  // Índice comienza en 0
    println!("Acceso directo: el segundo elemento es {}", segundo);

    // Descomentar la siguiente línea causa panic al intentar acceder a un índice inexistente
    // let incorrecto = v[10]; 

    // Ejemplo de acceso seguro utilizando el método get
    match v.get(1) {
        Some(valor) => println!("Acceso con get: el segundo elemento es {}", valor),
        None => println!("Acceso con get: no existe ese elemento"),
    }

    // Ejemplo de acceso seguro fuera de rango con get
    match v.get(10) {
        Some(valor) => println!("Acceso con get: el elemento es {}", valor),
        None => println!("Acceso con get: no existe el elemento en esa posición"),
    }
}*/































/*fn main() {
    // Ejemplo 1: Crear un vector vacío especificando tipo explícito
    let v: Vec<i32> = Vec::new();
    println!("Vector vacío: {:?}", v);

    // Ejemplo 2: Crear vectores con valores iniciales usando la macro vec!
    let v_enteros = vec![1, 2, 3];
    println!("Vector con enteros: {:?}", v_enteros);

    let v_nombres = vec!["Ana", "Luis", "Carlos"];
    println!("Vector con nombres: {:?}", v_nombres);

    let v_decimales = vec![2.5, 3.7, 4.1];
    println!("Vector con decimales: {:?}", v_decimales);

    // Ejemplo 3: Crear un vector vacío mutable y agregar elementos dinámicamente
    let mut v_dinamico = Vec::new(); 
    v_dinamico.push(10);
    v_dinamico.push(20);
    v_dinamico.push(30);
    println!("Vector dinámico después de agregar elementos: {:?}", v_dinamico);
}*/
