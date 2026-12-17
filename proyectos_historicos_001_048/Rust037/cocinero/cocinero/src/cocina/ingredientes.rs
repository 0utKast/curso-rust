// pub: totalmente público
pub fn mostrar() {
    println!("Lista de ingredientes pública");
}

// pub(crate): accesible en todo el crate
pub(crate) fn interno() {
    println!("Ingrediente interno al crate");
}

// privado: solo ingredientes.rs
fn solo_ingredientes() {
    println!("Solo para el módulo ingredientes");
}

// pub(in crate::cocina): solo visible desde cocina y submódulos
pub(in crate::cocina) fn secreto() {
    println!("Ingrediente secreto solo visible desde cocina.rs");
}
