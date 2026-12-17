pub fn hacer_pedido() {
    // Llamadas válidas
    crate::cocina::pedir_inventario();
    crate::cocina::pedir_ingrediente();
    crate::cocina::pedir_limpieza();
    crate::cocina::limpiar_crate(); 

    // Las siguientes fallarían si las descomentas:
    // crate::cocina::inventario_privado(); // ❌ no es visible
    // crate::cocina::inventario_super();   // ❌ no es visible (solo para lib.rs)
    
}