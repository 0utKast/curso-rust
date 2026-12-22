use std::path::PathBuf;

use rustgrep::{
    Coincidencia, Config, ErrorCli, ResumenEjecucion, VAR_IGNORAR_MAYUSCULAS, buscar,
    formatear_resumen, formatear_salida, interpretar_booleano_entorno, run_with_writers,
};

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

#[test]
fn test_tdd_buscar_sensible_e_insensible_zero_copy() {
    let contenido = "\
INFO arranque limpio
error cabecera ausente
ERROR timeout replica
Error certificado TLS";

    let sensibles = buscar("error", contenido, false);
    assert_eq!(
        sensibles,
        vec![Coincidencia {
            numero_linea: 2,
            texto: "error cabecera ausente",
        }]
    );

    let insensibles = buscar("error", contenido, true);
    assert_eq!(insensibles.len(), 3);
    assert_eq!(insensibles[0].numero_linea, 2);
    assert_eq!(insensibles[1].numero_linea, 3);
    assert_eq!(insensibles[2].numero_linea, 4);
    assert!(buscar("", contenido, false).is_empty());
}

#[test]
fn test_entorno_interpreta_booleanos_sin_trampa_is_ok() {
    for verdadero in ["1", "true", "TRUE", "yes", "si", "  True "] {
        assert_eq!(interpretar_booleano_entorno(verdadero), Ok(true));
    }
    for falso in ["", "0", "false", "FALSE", "no", "  0 "] {
        assert_eq!(interpretar_booleano_entorno(falso), Ok(false));
    }
    assert_eq!(
        interpretar_booleano_entorno("talvez"),
        Err(ErrorCli::VariableEntornoInvalida {
            nombre: VAR_IGNORAR_MAYUSCULAS,
            valor: "talvez".to_string(),
        })
    );
}

#[test]
fn test_precedencia_cli_sobre_entorno_y_defecto() {
    let base = args(&["rustgrep", "error", "datos/servidor_demo.log"]);
    assert!(!Config::build_with_env(&base, None).unwrap().ignorar_mayusculas);
    assert!(
        Config::build_with_env(&base, Some("1"))
            .unwrap()
            .ignorar_mayusculas
    );
    assert!(
        !Config::build_with_env(&base, Some("0"))
            .unwrap()
            .ignorar_mayusculas
    );

    let con_s = args(&["rustgrep", "-s", "error", "datos/servidor_demo.log"]);
    assert!(
        !Config::build_with_env(&con_s, Some("true"))
            .unwrap()
            .ignorar_mayusculas
    );

    let con_i = args(&["rustgrep", "-i", "error", "datos/servidor_demo.log"]);
    assert!(
        Config::build_with_env(&con_i, Some("0"))
            .unwrap()
            .ignorar_mayusculas
    );
}

#[test]
fn test_config_flags_completos_y_separador_doble_guion() {
    let items = args(&[
        "rustgrep",
        "--ignore-case",
        "--line-number",
        "--count",
        "--summary",
        "--",
        "-WARN",
        "datos/servidor_demo.log",
    ]);
    let cfg = Config::build_with_env(&items, None).unwrap();
    assert_eq!(cfg.patron, "-WARN");
    assert_eq!(cfg.ruta_archivo, PathBuf::from("datos/servidor_demo.log"));
    assert!(cfg.ignorar_mayusculas);
    assert!(cfg.mostrar_numeros);
    assert!(cfg.solo_conteo);
    assert!(cfg.mostrar_resumen);
}

#[test]
fn test_config_errores_cli_y_entorno_invalido() {
    assert_eq!(
        Config::build_with_env(&args(&["rustgrep", "solo_patron"]), None),
        Err(ErrorCli::FaltanArgumentos)
    );
    assert_eq!(
        Config::build_with_env(&args(&["rustgrep", "-z", "a", "b"]), None),
        Err(ErrorCli::FlagDesconocido("-z".to_string()))
    );
    assert_eq!(
        Config::build_with_env(&args(&["rustgrep", "a", "b", "c"]), None),
        Err(ErrorCli::ArgumentosSobrantes(vec!["c".to_string()]))
    );
    assert_eq!(
        Config::build_with_env(&args(&["rustgrep", "", "datos/servidor_demo.log"]), None),
        Err(ErrorCli::PatronVacio)
    );
    assert_eq!(
        Config::build_with_env(&args(&["rustgrep", "error", "log.txt"]), Some("quizas")),
        Err(ErrorCli::VariableEntornoInvalida {
            nombre: VAR_IGNORAR_MAYUSCULAS,
            valor: "quizas".to_string(),
        })
    );
}

#[test]
fn test_formatear_salida_numeros_y_conteo() {
    let coincidencias = vec![
        Coincidencia {
            numero_linea: 4,
            texto: "ERROR timeout",
        },
        Coincidencia {
            numero_linea: 9,
            texto: "Error TLS",
        },
    ];

    let cfg_num = Config::build_with_env(&args(&["rustgrep", "-n", "error", "f.log"]), None)
        .unwrap();
    assert_eq!(
        formatear_salida(&coincidencias, &cfg_num),
        "4:ERROR timeout\n9:Error TLS"
    );

    let cfg_cnt = Config::build_with_env(&args(&["rustgrep", "-c", "error", "f.log"]), None)
        .unwrap();
    assert_eq!(formatear_salida(&coincidencias, &cfg_cnt), "2");
}

#[test]
fn test_formatear_resumen_estructurado() {
    let resumen = ResumenEjecucion {
        patron: "error".to_string(),
        ruta_archivo: PathBuf::from("datos/servidor_demo.log"),
        ignorar_mayusculas: true,
        total_lineas: 12,
        coincidencias: 4,
    };
    assert_eq!(
        formatear_resumen(&resumen),
        "[rustgrep] archivo=datos/servidor_demo.log patron='error' modo=insensible lineas=12 coincidencias=4"
    );
}

#[test]
fn test_run_with_writers_separa_stdout_y_stderr_en_memoria() {
    let cfg = Config::build_with_env(
        &args(&[
            "rustgrep",
            "-n",
            "-m",
            "error",
            "datos/servidor_demo.log",
        ]),
        Some("1"),
    )
    .unwrap();

    let mut out = Vec::new();
    let mut err = Vec::new();
    let resumen = run_with_writers(&cfg, &mut out, &mut err).unwrap();

    let stdout_txt = String::from_utf8(out).unwrap();
    let stderr_txt = String::from_utf8(err).unwrap();

    assert_eq!(resumen.total_lineas, 12);
    assert_eq!(resumen.coincidencias, 4);
    assert_eq!(stdout_txt.lines().count(), 4);
    assert!(stdout_txt.contains("4:2026-12-19 08:01:45 ERROR"));
    assert!(stdout_txt.contains("6:2026-12-19 08:03:18 error"));
    assert!(!stdout_txt.contains("[rustgrep]"));
    assert_eq!(
        stderr_txt.trim(),
        "[rustgrep] archivo=datos/servidor_demo.log patron='error' modo=insensible lineas=12 coincidencias=4"
    );
}

#[test]
fn test_run_with_writers_sin_summary_deja_stderr_vacio() {
    let cfg = Config::build_with_env(
        &args(&["rustgrep", "-c", "-s", "error", "datos/servidor_demo.log"]),
        Some("1"),
    )
    .unwrap();

    let mut out = Vec::new();
    let mut err = Vec::new();
    let resumen = run_with_writers(&cfg, &mut out, &mut err).unwrap();

    assert_eq!(resumen.coincidencias, 1);
    assert_eq!(String::from_utf8(out).unwrap().trim(), "1");
    assert!(err.is_empty());
}

#[test]
fn test_run_con_archivo_inexistente_devuelve_error_sin_panic() {
    let cfg = Config::build_with_env(
        &args(&["rustgrep", "error", "datos/no_existe.log"]),
        None,
    )
    .unwrap();

    let mut out = Vec::new();
    let mut err = Vec::new();
    let resultado = run_with_writers(&cfg, &mut out, &mut err);
    assert!(resultado.is_err());
    assert!(out.is_empty());
    assert!(err.is_empty());
}
