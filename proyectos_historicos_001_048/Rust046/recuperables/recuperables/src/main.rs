
use std::fs::File;
use std::io::ErrorKind;

fn main() {
    let path = "archivo_inexistente.txt";

    match File::open(path) {
        Ok(_file) => {
            println!("Archivo abierto con éxito: '{}'.", path);
        }
        Err(error) => {
            // Representación Display
            println!("Display: {}", error);

            // Representación Debug y Pretty Debug
            println!("Debug   ({{:?}}): {:?}", error);
            println!("Pretty  ({{:#?}}): {:#?}", error);

            // Más información del error
            println!("ErrorKind: {:?}", error.kind());
            println!(
                "Código OS (raw_os_error): {}",
                error.raw_os_error().unwrap_or(-1)
            );

            // Intentar recuperación: crear archivo si no existe
            if error.kind() == ErrorKind::NotFound {
                match File::create(path) {
                    Ok(_) => println!("El archivo no existía; se ha creado '{}'.", path),
                    Err(e2) => println!("No se pudo crear '{}': {}", path, e2),
                }
            } else {
                println!("No se intentará recuperar de este tipo de error.");
            }
        }
    }

    println!("El programa continúa ejecutándose. (No hubo panic.)");
}





















/*use std::fs::File;
fn main() {
    let file_result = File::open("hola.txt");
    let _file = match file_result {
        Ok(f) => f,
        Err(error) => panic!("Error al abrir archivo: {:?}", error),
    };
}*/















/*enum Result<T, E> {
    Ok(T),   // Éxito. Devuelve valor de tipo T.
    Err(E),  // Error. Devuelve valor de tipo E.
}*/










/*use std::fs::File;
use std::io::{self, Write};

fn main() {
    let mut file: Option<File> = None;

    loop {
        print!("Por favor, introduzca el nombre del archivo (o 'salir' para terminar): ");
        io::stdout().flush().expect("No se pudo vaciar stdout");

        let mut filename = String::new();
        io::stdin().read_line(&mut filename).expect("Fallo al leer la línea");
        let filename = filename.trim();

        if filename.eq_ignore_ascii_case("salir") {
            println!("Saliendo del programa.");
            break;
        }

        match File::open(filename) {
            Ok(_f) => {
                println!("Archivo abierto con éxito.");
                file = Some(_f);
                break;
            },
            Err(_) => {
                println!("El archivo no se ha podido cargar. Por favor, intente con otro nombre de archivo o escriba 'salir' para terminar.");
            }
        }
    }

    if let Some(_f) = file {
        // Aquí puedes trabajar con el archivo 'f'
        println!("Podemos trabajar con el archivo ahora.");
        // Por ejemplo, leer su contenido, etc.
    } else {
        println!("No se pudo trabajar con ningún archivo.");
    }
}*/




