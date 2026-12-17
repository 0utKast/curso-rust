// Definimos una struct tipo unidad
struct SiempreVerdadero;

// Definimos un trait personalizado que compara elementos
trait Comparar<T> {
    fn siempre_igual(&self, otro: T) -> bool;
}

// Implementamos el trait para nuestra struct tipo unidad
impl<T> Comparar<T> for SiempreVerdadero {
    fn siempre_igual(&self, _: T) -> bool {
        true
    }
}

fn main() {
    let comparador = SiempreVerdadero;

    // Probamos la comparación con distintos tipos
    let resultado1 = comparador.siempre_igual(10); // entero
    let resultado2 = comparador.siempre_igual("hola"); // cadena
    let resultado3 = comparador.siempre_igual(vec![1, 2, 3]); // vector

    println!("Resultados: {}, {}, {}", resultado1, resultado2, resultado3);
    // Mostrará: Resultados: true, true, true
}






/*// Definición de una struct tipo unidad
struct SiempreIgual;

fn main() {
    // Instanciamos la struct tipo unidad
    let instancia = SiempreIgual;
}*/

/*// Definimos structs de tupla
struct Coordenadas(f64, f64);
struct Pantalla(u32, u32);

fn main() {
    // Instanciamos structs de tupla
    let madrid = Coordenadas(40.4168, -3.7038);
    let resolucion_full_hd = Pantalla(1920, 1080);

    // Desestructuramos directamente los valores en variables individuales
    let Coordenadas(latitud, longitud) = madrid;
    let Pantalla(ancho, alto) = resolucion_full_hd;

    // Usamos las variables ya desestructuradas
    println!("Madrid se encuentra en: ({latitud}, {longitud})");
    println!("La resolución de pantalla es: {ancho}x{alto}");
}*/

/*// Definimos una struct tupla para representar una ubicación geográfica
struct Coordenadas(f64, f64);

// Definimos otra struct tupla para representar las dimensiones de una pantalla
struct Pantalla(u32, u32);

struct Alumno {
    nombre: String,
    edad: u8,
    curso: String,
    activo: bool,
}

fn main() {
    // Creamos instancias de las structs con valores concretos
    let madrid = Coordenadas(40.4168, -3.7038);
    let resolucion_full_hd = Pantalla(1920, 1080);

    // Usamos las instancias en pantalla
    println!("Madrid se encuentra en: ({}, {})", madrid.0, madrid.1);
    println!(
        "La resolución de pantalla es: {}x{}",
        resolucion_full_hd.0, resolucion_full_hd.1
    );
}*/

/*struct Alumno {
    nombre: String,
    edad: u8,
    curso: String,
    activo: bool,
}

fn main() {
    // instancia original de Alumno
    let alumno1 = Alumno {
        nombre: String::from("Marcos López"),
        edad: 22,
        curso: String::from("Física"),
        activo: true,
    };

    // creamos una nueva instancia usando sintaxis de sustitución
    let alumno2 = Alumno {
        curso: String::from("Astrofísica"),
        ..alumno1 // el resto de campos se toman de alumno1
    };

    println!(
        "El alumno {} tiene {} años, estudia {} y está activo: {}",
        alumno2.nombre, alumno2.edad, alumno2.curso, alumno2.activo
    );
}*/

/*struct Alumno {
    nombre: String,
    edad: u8,
    curso: String,
    activo: bool,
}

fn main() {
    // instancia original de Alumno
    let alumno1 = Alumno {
        nombre: String::from("Laura García"),
        edad: 20,
        curso: String::from("Ingeniería Informática"),
        activo: true,
    };

    // creamos una nueva instancia sin sintaxis de sustitución
    let alumno2 = Alumno {
        nombre: alumno1.nombre,
        edad: alumno1.edad,
        curso: String::from("Inteligencia Artificial"),
        activo: alumno1.activo,
    };

    println!(
        "El alumno {} tiene {} años, estudia {} y está activo: {}",
        alumno2.nombre, alumno2.edad, alumno2.curso, alumno2.activo
    );
    /* //Este código produce error, al haber movido alumno1.nombre
    println!(
        "El alumno {} tiene {} años, estudia {} y está activo: {}",
        alumno1.nombre, alumno1.edad, alumno1.curso, alumno1.activo
    );*/
}*/
