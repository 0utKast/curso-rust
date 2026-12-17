fn receta_secreta() {
    println!("La receta secreta solo es visible dentro de cocina.rs");
}

pub fn preparar_plato() {
    receta_secreta(); // ✅ Acceso permitido: mismo módulo
    println!("Plato preparado.");
}
