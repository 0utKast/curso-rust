pub mod ingredientes;
pub mod limpieza;

fn inventario_privado() {
    println!("Inventario privado solo para cocina.rs");
}

// pub(super): visible para el módulo padre (lib.rs), no más allá
pub(super) fn inventario_super() {
    println!("Inventario visible para lib.rs (el padre inmediato)");
}

// pub(crate): visible en todo el crate, pero NO desde fuera
pub(crate) fn limpiar_crate() {
    println!("Limpieza visible para cualquier módulo del crate");
}

// pub: visible desde cualquier crate externo (si lo usas)
pub fn preparar() {
    println!("Preparando desde la cocina (público total)");
}

// Acceso indirecto para probar los distintos casos
pub fn pedir_inventario() {
    inventario_privado();
    inventario_super();
}

pub fn pedir_ingrediente() {
    ingredientes::mostrar();
    ingredientes::secreto(); // Solo dentro del módulo, no fuera
}

pub fn pedir_limpieza() {
    limpieza::desinfectar();
    limpieza::barrer();
}

