mod interfaz; // Indicamos que existe un módulo 'interfaz.rs' en la misma carpeta

pub fn lanzar() {
    interfaz::entrada::menu(); // Llamamos a una función pública en un submódulo
}
