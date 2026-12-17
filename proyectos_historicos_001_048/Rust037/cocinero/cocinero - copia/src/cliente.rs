pub fn pedir_plato() {
    //cocina::receta_secreta(); // ❌ ERROR: función privada, no accesible aquí
    crate::cocina::preparar_plato(); // CORRECTO: función pública, sí accesible desde aquí.
    println!("El cliente pide un plato.");
}
