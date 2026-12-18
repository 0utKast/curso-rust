use std::cell::Cell;
use std::collections::HashMap;

use ep050_utility_traits_y_operadores::{
    ErrorPuerto, ErrorVec2D, GuardiaContador, PuertoRed, ResumenTecnico, TextoSeguro, Vec2D,
    buscar_alias, contar_palabras, integrar_movimiento, longitud_sin_espacios,
};

#[test]
fn test_blanket_implementation_resumen_tecnico() {
    let v = Vec2D::new(1.0, 2.0);
    let ficha = v.ficha_tecnica();
    assert!(ficha.contains("Display=[(1.00, 2.00)]"));
    assert!(ficha.contains("Debug=[Vec2D { x: 1.0, y: 2.0 }]"));
}

#[test]
fn test_drop_determinista_y_mem_drop() {
    let liberaciones = Cell::new(0);
    let g1 = GuardiaContador {
        id: 1,
        contador: &liberaciones,
    };
    {
        let _g2 = GuardiaContador {
            id: 2,
            contador: &liberaciones,
        };
        assert_eq!(liberaciones.get(), 0);
    }
    assert_eq!(liberaciones.get(), 1);
    drop(g1);
    assert_eq!(liberaciones.get(), 2);
}

#[test]
fn test_deref_coercion_y_asref() {
    let ts = TextoSeguro::nuevo("hola rust 2024");
    assert_eq!(longitud_sin_espacios(&ts), 12);
    assert_eq!(contar_palabras(&ts), 3);
    assert_eq!(contar_palabras("cuatro palabras de prueba"), 4);
    assert_eq!(contar_palabras(String::from("dos palabras")), 2);
}

#[test]
fn test_from_tryfrom_y_borrow_en_hashmap() {
    let p: PuertoRed = 3000_u16.into();
    assert_eq!(p.puerto(), 3000);
    assert_eq!(PuertoRed::try_from(80_u32).map(PuertoRed::puerto), Ok(80));
    assert_eq!(PuertoRed::try_from(0_u32), Err(ErrorPuerto::PuertoCero));
    assert_eq!(
        PuertoRed::try_from(99_999_u32),
        Err(ErrorPuerto::FueraDeRango(99_999))
    );

    let mut mapa = HashMap::new();
    mapa.insert(String::from("postgres"), 5432);
    assert_eq!(buscar_alias(&mapa, "postgres"), Some(5432));
    assert_eq!(buscar_alias(&mapa, "redis"), None);
}

#[test]
fn test_desafio_050_vec2d_operadores_aritmeticos() {
    let a = Vec2D::new(3.0, 4.0);
    let b = Vec2D::new(1.0, -2.0);
    assert_eq!(a + b, Vec2D::new(4.0, 2.0));
    assert_eq!(a - b, Vec2D::new(2.0, 6.0));
    assert_eq!(a * 2.0, Vec2D::new(6.0, 8.0));
    assert_eq!(2.0 * a, Vec2D::new(6.0, 8.0));
    assert_eq!(-b, Vec2D::new(-1.0, 2.0));
    assert!((a.magnitud() - 5.0).abs() < 1e-12);
    assert!((a.producto_punto(b) - (-5.0)).abs() < 1e-12);

    let mut acum = a;
    acum += b;
    assert_eq!(acum[0], 4.0);
    assert_eq!(acum[1], 2.0);
}

#[test]
#[should_panic(expected = "indice fuera de rango en Vec2D")]
fn test_desafio_050_index_fuera_de_rango() {
    let v = Vec2D::new(1.0, 2.0);
    let _ = v[2];
}

#[test]
fn test_desafio_050_conversiones_e_integracion() {
    assert_eq!(Vec2D::from((2.5, -1.5)), Vec2D::new(2.5, -1.5));
    assert_eq!(Vec2D::from([4.0, 9.0]), Vec2D::new(4.0, 9.0));
    assert_eq!(Vec2D::try_from(" 3.5 , -2.0 "), Ok(Vec2D::new(3.5, -2.0)));
    assert_eq!(Vec2D::try_from("invalido"), Err(ErrorVec2D::FormatoInvalido));
    assert!(matches!(
        Vec2D::try_from("3.0, abc"),
        Err(ErrorVec2D::NumeroInvalido(_))
    ));

    let p = integrar_movimiento([1.0, 2.0], [10.0, -4.0], 0.5);
    assert_eq!(p, Vec2D::new(6.0, 0.0));
}

#[test]
fn test_partialeq_nan_no_es_reflexivo() {
    let nan = Vec2D::new(f64::NAN, 1.0);
    assert_ne!(nan, nan);
}
