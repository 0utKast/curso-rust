use ep049_lifetimes_y_rust_2024::{
    Extracto, RegistroLog, el_mas_largo, el_mas_largo_con_anuncio, elegir_principal,
    es_error_critico_rust2024, filtrar_errores_zero_copy, filtrar_palabras_largas,
    mensaje_estatico, parsear_log_zero_copy, primera_palabra,
};

#[test]
fn test_el_mas_largo_ambos_alcances() {
    let largo = String::from("abcdefghijklmnop");
    {
        let corto = String::from("xyz");
        assert_eq!(el_mas_largo(&largo, &corto), "abcdefghijklmnop");
    }
}

#[test]
fn test_elision_y_lifetimes_independientes() {
    assert_eq!(primera_palabra("hola mundo rust"), "hola");
    assert_eq!(primera_palabra("unico"), "unico");

    let s1 = String::from("sobrevive");
    let salida = {
        let s2 = String::from("muere pronto");
        elegir_principal(&s1, &s2)
    };
    assert_eq!(salida, "sobrevive");
}

#[test]
fn test_struct_con_referencias_y_static() {
    let linea = String::from("ERROR: fallo controlado");
    let ext = Extracto { linea: &linea };
    assert_eq!(ext.nivel_o_defecto(), "ERROR");
    assert_eq!(ext.anunciar_y_devolver("ok"), "ok");
    assert!(mensaje_estatico().contains("'static"));
}

#[test]
fn test_generics_bounds_y_lifetimes() {
    let (res, aviso) = el_mas_largo_con_anuncio("alfa", "omega", "Ep.49");
    assert_eq!(res, "omega");
    assert_eq!(aviso, "Aviso: Ep.49");
}

#[test]
fn test_rust_2024_rpit_use_lifetime() {
    let texto = String::from("rust lifetimes cargo ownership");
    let palabras: Vec<&str> = {
        let temp = String::from("x");
        filtrar_palabras_largas(&texto, &temp, 6).collect()
    };
    assert_eq!(palabras, vec!["lifetimes", "ownership"]);
}

#[test]
fn test_desafio_049_parseo_zero_copy_valido_e_invalido() {
    let linea = "[2026-12-17T05:10:00Z] WARN allocator: fragmentacion del 12%: revisar arena";
    let parsed = parsear_log_zero_copy(linea).expect("Debe parsear un log valido");
    assert_eq!(
        parsed,
        RegistroLog {
            timestamp: "2026-12-17T05:10:00Z",
            nivel: "WARN",
            modulo: "allocator",
            mensaje: "fragmentacion del 12%: revisar arena",
        }
    );

    assert_eq!(parsear_log_zero_copy("sin corchetes"), None);
    assert_eq!(parsear_log_zero_copy("[] ERROR mod: msg"), None);
    assert_eq!(parsear_log_zero_copy("[ts] ERROR : sin modulo"), None);
}

#[test]
fn test_desafio_049_filtrar_errores_zero_copy_independiente_del_filtro() {
    let lote = "\
[t1] INFO boot: ok
[t2] error net: timeout
[t3] ERROR disk: sector danado";
    let resultados = {
        let filtro_local = String::from("ERROR");
        filtrar_errores_zero_copy(lote, &filtro_local)
    };
    assert_eq!(resultados.len(), 2);
    assert_eq!(resultados[0].modulo, "net");
    assert_eq!(resultados[1].modulo, "disk");
}

#[test]
fn test_rust_2024_let_chains_error_critico() {
    let critico = "[2026-12-17T05:00:02Z] ERROR borrow_checker: vida util insuficiente";
    let otro = "[2026-12-17T05:00:05Z] ERROR ffi_bridge: puntero nulo";
    let info = "[2026-12-17T05:00:01Z] INFO borrow_checker: todo ok";

    assert!(es_error_critico_rust2024(critico));
    assert!(!es_error_critico_rust2024(otro));
    assert!(!es_error_critico_rust2024(info));
}
