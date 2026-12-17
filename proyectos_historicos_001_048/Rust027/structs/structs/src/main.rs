// Definición de la struct
struct Alumno {
    nombre: String,
    curso: String,
    edad: u8,
    notas: Vec<f32>,
}

// Función que crea una instancia implícitamente con parámetros
// Ahora las notas se establecen automáticamente por defecto.
fn crear_alumno(nombre: String, curso: String, edad: u8) -> Alumno {
    Alumno {
        nombre,
        curso,
        edad,
        notas: vec![6.0, 7.0, 8.0], // Valores predeterminados
    }
}

fn main() {
    // Creando instancia mediante la función, sin necesidad de notas
    let nuevo_alumno = crear_alumno(
        String::from("Carlos Martínez"),
        String::from("Empresariales"),
        28,
    );

    // Mostrando los datos de la instancia creada
    println!("Nombre: {}", nuevo_alumno.nombre);
    println!("Curso: {}", nuevo_alumno.curso);
    println!("Edad: {}", nuevo_alumno.edad);
    println!("Notas: {:?}", nuevo_alumno.notas);
}

/*// Definición de la struct
struct Alumno {
    nombre: String,
    curso: String,
    edad: u8,
    notas: Vec<f32>,
}

// Función que crea una instancia implícitamente con parámetros
fn crear_alumno(nombre: String, curso: String, edad: u8, notas: Vec<f32>) -> Alumno {
    Alumno {
        nombre, // sintaxis abreviada cuando el nombre coincide con el del parámetro
        curso,
        edad,
        notas,
    } // No se usa punto y coma para que sea devuelto implícitamente
}

fn main() {
    // Creando instancia mediante la función
    let nuevo_alumno = crear_alumno(
        String::from("Carlos Martínez"),
        String::from("Empresariales"),
        28,
        vec![8.5, 9.0, 7.5],
    );

    // Mostrando los datos de la instancia creada
    println!("Nombre: {}", nuevo_alumno.nombre);
    println!("Curso: {}", nuevo_alumno.curso);
    println!("Edad: {}", nuevo_alumno.edad);
    println!("Notas: {:?}", nuevo_alumno.notas);
}*/

/*struct Alumno {
    nombre: String,
    curso: String,
    edad: u8,
    notas: Vec<f32>,
}

fn main() {
    // Ejemplo básico de cómo instanciar la struct Alumno
    let alumno1 = Alumno {
        nombre: String::from("María López"),
        curso: String::from("Ingeniería Informática"),
        edad: 20,
        notas: vec![8.5, 9.0, 7.5],
    };

    let mut alumno2 = Alumno {
        nombre: String::from("Juan Preciado "),
        curso: String::from("Turismo"),
        edad: 22,
        notas: vec![6.5, 6.0, 8.5],
    };
    //modificando datos de alumno2
    alumno2.curso = String::from("Deportes");
    // Uso sencillo de los campos
    println!("Nombre del alumno: {}", alumno1.nombre);
    println!("Edad: {}", alumno1.edad);
    println!("Curso: {}", alumno1.curso);
    println!("Notas: {:?}", alumno1.notas);
    println!("Curso alumno2: {}", alumno2.curso);
}*/

/*// Definición de la struct
struct Cliente {
    nombre: String,
    correo: String,
    edad: u8,
    activo: bool,
}

// Función que crea una instancia implícitamente con parámetros
fn crear_cliente(nombre: String, correo: String, edad: u8) -> Cliente {
    Cliente {
        nombre, // sintaxis abreviada cuando el nombre coincide con el del parámetro
        correo,
        edad,
        activo: true,
    } // No se usa punto y coma para que sea devuelto implícitamente
}

fn main() {
    // Creando instancia mediante la función
    let nuevo_cliente = crear_cliente(
        String::from("Carlos Martínez"),
        String::from("carlos.martinez@correo.com"),
        28,
    );

    // Mostrando los datos de la instancia creada
    println!("Nombre: {}", nuevo_cliente.nombre);
    println!("Correo: {}", nuevo_cliente.correo);
    println!("Edad: {}", nuevo_cliente.edad);
    println!("Activo: {}", nuevo_cliente.activo);
}*/

/*// Struct que almacena datos básicos de un cliente
struct Cliente {
    activo: bool,
    nombre: String,
    correo: String,
    numero_accesos: u32,
}

fn main() {
    // Creación de una instancia de la struct Cliente
    let cliente1 = Cliente {
        activo: true,
        nombre: String::from("María López"),
        correo: String::from("maria.lopez@example.com"),
        numero_accesos: 3,
    };

    // Mostrando datos de cliente1
    println!("Cliente: {}", cliente1.nombre);
    println!("Correo: {}", cliente1.correo);
    println!("Activo: {}", cliente1.activo);
    println!("Número de accesos: {}", cliente1.numero_accesos);

    //Creación de una segunda instancia (mutable) de la struct Cliente
    let mut cliente2 = Cliente {
        activo: true,
        nombre: String::from("Pedro Param"),
        correo: String::from("pedro.param@example.com"),
        numero_accesos: 4,
    };

    // Mostrando datos de cliente2
    println!("Cliente: {}", cliente2.nombre);
    println!("Correo: {}", cliente2.correo);
    println!("Activo: {}", cliente2.activo);
    println!("Número de accesos: {}", cliente2.numero_accesos);

    //modificando datos de cliente2
    cliente2.correo = String::from("otroemail@example.com");

    //mostrando datos modificados de cliente2
    println!("Correo: {}", cliente2.correo);
}*/
