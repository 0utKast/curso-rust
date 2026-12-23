use std::io::{self, Cursor, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use clap::Parser;
use rustgrep::{
    Cli, ErrorRustgrep, ResumenEjecucion, buscar_en_lector, formatear_resumen, run_with_io,
};

#[test]
fn test_clap_flags_cortos_largos_y_separador_doble_guion() {
    let cli = Cli::try_parse_from([
        "rustgrep",
        "--ignore-case",
        "--line-number",
        "--count",
        "--summary",
        "--",
        "-WARN",
        "datos/servidor_demo.log",
    ])
    .unwrap();

    assert!(cli.ignorar_mayusculas());
    assert!(cli.line_number);
    assert!(cli.count);
    assert!(cli.summary);
    assert_eq!(cli.patron, "-WARN");
    assert_eq!(cli.archivos, vec![PathBuf::from("datos/servidor_demo.log")]);
}

#[test]
fn test_clap_case_sensitive_gana_sobre_ignore_case() {
    let cli_s = Cli::try_parse_from(["rustgrep", "-i", "-s", "error"]).unwrap();
    assert!(!cli_s.ignorar_mayusculas());

    let cli_i = Cli::try_parse_from(["rustgrep", "-s", "-i", "error"]).unwrap();
    assert!(cli_i.ignorar_mayusculas());
}

#[test]
fn test_clap_sin_archivos_activa_stdin_por_defecto() {
    let cli = Cli::try_parse_from(["rustgrep", "ERROR"]).unwrap();
    assert!(cli.archivos.is_empty());
    assert_eq!(cli.patron, "ERROR");
}

#[test]
fn test_buscar_en_lector_streaming_en_memoria() {
    let cli = Cli::try_parse_from(["rustgrep", "-i", "-n", "error"]).unwrap();
    let datos = "INFO inicio\nERROR timeout\nerror cabecera\nOK cierre\n";
    let mut out = Vec::new();

    let (lineas, hits) =
        buscar_en_lector(Cursor::new(datos), "stdin", false, &cli, &mut out).unwrap();

    assert_eq!(lineas, 4);
    assert_eq!(hits, 2);
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "2:ERROR timeout\n3:error cabecera\n"
    );
}

#[test]
fn test_buscar_en_lector_modo_conteo_y_origen() {
    let cli = Cli::try_parse_from(["rustgrep", "-i", "-c", "error"]).unwrap();
    let datos = "ERROR uno\nINFO dos\nError tres\n";
    let mut out = Vec::new();

    let (lineas, hits) =
        buscar_en_lector(Cursor::new(datos), "api.log", true, &cli, &mut out).unwrap();

    assert_eq!(lineas, 3);
    assert_eq!(hits, 2);
    assert_eq!(String::from_utf8(out).unwrap(), "api.log:2\n");
}

#[test]
fn test_buscar_en_lector_rechaza_patron_vacio() {
    let cli = Cli::try_parse_from(["rustgrep", ""]).unwrap();
    let mut out = Vec::new();

    let err = buscar_en_lector(Cursor::new("hola\n"), "stdin", false, &cli, &mut out).unwrap_err();
    assert!(matches!(err, ErrorRustgrep::PatronVacio));
    assert!(out.is_empty());
}

#[test]
fn test_run_with_io_multifile_prefija_archivo() {
    let cli = Cli::try_parse_from([
        "rustgrep",
        "-i",
        "-n",
        "-m",
        "error",
        "datos/servidor_demo.log",
        "datos/api_demo.log",
    ])
    .unwrap();
    let mut out = Vec::new();
    let mut err = Vec::new();

    let resumen = run_with_io(&cli, Cursor::new(""), &mut out, &mut err).unwrap();
    let stdout_txt = String::from_utf8(out).unwrap();
    let stderr_txt = String::from_utf8(err).unwrap();

    assert_eq!(resumen.fuentes, 2);
    assert_eq!(resumen.total_lineas, 20);
    assert_eq!(resumen.coincidencias, 7);
    assert!(stdout_txt.contains("datos/servidor_demo.log:4:"));
    assert!(stdout_txt.contains("datos/api_demo.log:3:"));
    assert_eq!(
        stderr_txt.trim(),
        "[rustgrep] fuentes=2 patron='error' modo=insensible lineas=20 coincidencias=7"
    );
}

#[test]
fn test_run_with_io_archivo_inexistente_devuelve_thiserror() {
    let cli = Cli::try_parse_from(["rustgrep", "error", "datos/no_existe.log"]).unwrap();
    let mut out = Vec::new();
    let mut err = Vec::new();

    let error = run_with_io(&cli, Cursor::new(""), &mut out, &mut err).unwrap_err();
    match error {
        ErrorRustgrep::AbrirArchivo { ruta, source } => {
            assert_eq!(ruta, PathBuf::from("datos/no_existe.log"));
            assert_eq!(source.kind(), io::ErrorKind::NotFound);
        }
        otro => panic!("se esperaba AbrirArchivo, llego: {otro:?}"),
    }
    assert!(out.is_empty());
    assert!(err.is_empty());
}

#[test]
fn test_formatear_resumen_estructurado() {
    let resumen = ResumenEjecucion {
        patron: "warn".to_string(),
        fuentes: 2,
        ignorar_mayusculas: false,
        total_lineas: 20,
        coincidencias: 3,
    };
    assert_eq!(
        formatear_resumen(&resumen),
        "[rustgrep] fuentes=2 patron='warn' modo=sensible lineas=20 coincidencias=3"
    );
}

#[test]
fn test_binario_real_lee_stdin_por_tuberia() {
    let bin = env!("CARGO_BIN_EXE_rustgrep");
    let mut child = Command::new(bin)
        .args(["-i", "-n", "-m", "error"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"INFO arranque\nERROR red\nerror disco\n")
        .unwrap();
    let output = child.wait_with_output().unwrap();

    assert!(output.status.success());
    let stdout_txt = String::from_utf8(output.stdout).unwrap();
    let stderr_txt = String::from_utf8(output.stderr).unwrap();
    assert_eq!(stdout_txt, "2:ERROR red\n3:error disco\n");
    assert_eq!(
        stderr_txt.trim(),
        "[rustgrep] fuentes=1 patron='error' modo=insensible lineas=3 coincidencias=2"
    );
}

#[test]
fn test_binario_real_help_y_flag_invalido() {
    let bin = env!("CARGO_BIN_EXE_rustgrep");

    let ok_help = Command::new(bin).arg("--help").output().unwrap();
    assert!(ok_help.status.success());
    let help_txt = String::from_utf8(ok_help.stdout).unwrap();
    assert!(help_txt.contains("--ignore-case"));
    assert!(help_txt.contains("RUSTGREP_IGNORE_CASE"));

    let bad_flag = Command::new(bin)
        .args(["-z", "error", "datos/servidor_demo.log"])
        .output()
        .unwrap();
    assert_eq!(bad_flag.status.code(), Some(2));
    let err_txt = String::from_utf8(bad_flag.stderr).unwrap();
    assert!(err_txt.contains("unexpected argument '-z'"));
}

#[test]
fn test_binario_real_error_anyhow_encadenado() {
    let bin = env!("CARGO_BIN_EXE_rustgrep");
    let output = Command::new(bin)
        .args(["error", "datos/no_existe.log"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr_txt = String::from_utf8(output.stderr).unwrap();
    assert!(stderr_txt.contains("fallo ejecutando rustgrep para el patron 'error'"));
    assert!(stderr_txt.contains("no se pudo abrir 'datos/no_existe.log'"));
    assert!(stderr_txt.contains("Caused by:"));
}
