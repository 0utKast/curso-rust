use std::path::PathBuf;

use rustgrep::{Coincidencia, Config, ErrorCli, buscar, formatear_salida, run};

fn s(items: &[&str]) -> Vec<String> {
    items.iter().map(|v| (*v).to_string()).collect()
}

#[test]
fn test_config_basica_valida() {
    let args = s(&["rustgrep", "ERROR", "datos/servidor_demo.log"]);
    let cfg = Config::build(&args).expect("configuracion valida");

    assert_eq!(cfg.patron, "ERROR");
    assert_eq!(cfg.ruta_archivo, PathBuf::from("datos/servidor_demo.log"));
    assert!(!cfg.ignorar_mayusculas);
    assert!(!cfg.mostrar_numeros);
    assert!(!cfg.solo_conteo);
}

#[test]
fn test_config_flags_combinados_cortos_y_largos() {
    let args = s(&[
        "rustgrep",
        "-i",
        "-n",
        "--count",
        "error",
        "datos/servidor_demo.log",
    ]);
    let cfg = Config::build(&args).expect("flags validos");

    assert!(cfg.ignorar_mayusculas);
    assert!(cfg.mostrar_numeros);
    assert!(cfg.solo_conteo);
    assert_eq!(cfg.patron, "error");
}

#[test]
fn test_config_separador_doble_guion_permite_patron_con_guion() {
    let args = s(&["rustgrep", "--", "-WARN", "datos/servidor_demo.log"]);
    let cfg = Config::build(&args).expect("patron con guion permitido tras --");

    assert_eq!(cfg.patron, "-WARN");
    assert_eq!(cfg.ruta_archivo, PathBuf::from("datos/servidor_demo.log"));
}

#[test]
fn test_config_errores_faltan_argumentos_y_patron_vacio() {
    let faltan = s(&["rustgrep", "solo_patron"]);
    assert_eq!(Config::build(&faltan), Err(ErrorCli::FaltanArgumentos));

    let vacio = s(&["rustgrep", "", "datos/servidor_demo.log"]);
    assert_eq!(Config::build(&vacio), Err(ErrorCli::PatronVacio));
}

#[test]
fn test_config_error_flag_desconocido_y_sobrantes() {
    let desconocido = s(&["rustgrep", "-z", "error", "datos/servidor_demo.log"]);
    assert_eq!(
        Config::build(&desconocido),
        Err(ErrorCli::FlagDesconocido("-z".to_string()))
    );

    let sobrantes = s(&["rustgrep", "error", "a.log", "b.log", "c.log"]);
    assert_eq!(
        Config::build(&sobrantes),
        Err(ErrorCli::ArgumentosSobrantes(s(&["b.log", "c.log"])))
    );
}

#[test]
fn test_buscar_sensible_e_insensible_zero_copy() {
    let texto = "linea uno OK\nlinea dos ERROR\nlinea tres error\nlinea cuatro Error";

    let sensibles = buscar("ERROR", texto, false);
    assert_eq!(
        sensibles,
        vec![Coincidencia {
            numero_linea: 2,
            texto: "linea dos ERROR",
        }]
    );

    let insensibles = buscar("error", texto, true);
    assert_eq!(insensibles.len(), 3);
    assert_eq!(insensibles[0].numero_linea, 2);
    assert_eq!(insensibles[1].numero_linea, 3);
    assert_eq!(insensibles[2].numero_linea, 4);
}

#[test]
fn test_formatear_salida_numeros_y_conteo() {
    let coincidencias = vec![
        Coincidencia {
            numero_linea: 4,
            texto: "fallo de red",
        },
        Coincidencia {
            numero_linea: 11,
            texto: "fallo en disco",
        },
    ];

    let cfg_num = Config::build(&s(&["rustgrep", "-n", "fallo", "demo.log"]))
        .expect("config -n valida");
    assert_eq!(
        formatear_salida(&coincidencias, &cfg_num),
        "4:fallo de red\n11:fallo en disco"
    );

    let cfg_cnt = Config::build(&s(&["rustgrep", "-c", "fallo", "demo.log"]))
        .expect("config -c valida");
    assert_eq!(formatear_salida(&coincidencias, &cfg_cnt), "2");
}

#[test]
fn test_run_con_archivo_real_e_inexistente() {
    let cfg_ok = Config::build(&s(&[
        "rustgrep",
        "-i",
        "error",
        "datos/servidor_demo.log",
    ]))
    .expect("config valida");
    assert_eq!(run(&cfg_ok).expect("lectura correcta"), 4);

    let cfg_fail = Config::build(&s(&["rustgrep", "error", "datos/no_existe.log"]))
        .expect("config valida");
    assert!(run(&cfg_fail).is_err());
}
