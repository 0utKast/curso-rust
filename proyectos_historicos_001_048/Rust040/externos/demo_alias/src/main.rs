use std::io::Write; // Trait Write de std::io
use std::fmt::Write as FmtWrite; // Trait Write de std::fmt con alias
use std::io::Result as IoResult;
use std::fmt::Result as FmtResult;

fn escribir_archivo() -> IoResult<()> {
    let mut buffer = Vec::new();
    buffer.write_all(b"Hola, Rust!")?;
    println!("Escrito en el buffer: {:?}", buffer);
    Ok(())
}

fn formatear_texto() -> FmtResult {
    let mut texto = String::new();
    write!(&mut texto, "Número: {:.2}", 42.195)?;
    println!("Texto formateado: {}", texto);
    Ok(())
}

fn main() {
    match escribir_archivo() {
        Ok(_) => println!("Archivo escrito correctamente."),
        Err(e) => println!("Error de IO: {e}"),
    }
    match formatear_texto() {
        Ok(_) => println!("Texto formateado correctamente."),
        Err(e) => println!("Error de formato: {e}"),
    }
}


