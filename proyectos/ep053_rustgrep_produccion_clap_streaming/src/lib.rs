use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;

use clap::Parser;
use thiserror::Error;

/// Nombre oficial de la variable de entorno para controlar mayusculas.
pub const VAR_IGNORAR_MAYUSCULAS: &str = "RUSTGREP_IGNORE_CASE";

/// Errores tipados de la libreria `rustgrep` generados con `thiserror`.
#[derive(Debug, Error)]
pub enum ErrorRustgrep {
    #[error("el patron de busqueda no puede estar vacio")]
    PatronVacio,

    #[error("no se pudo abrir '{ruta}'")]
    AbrirArchivo {
        ruta: PathBuf,
        #[source]
        source: io::Error,
    },

    #[error("error leyendo flujo '{origen}'")]
    LeerFlujo {
        origen: String,
        #[source]
        source: io::Error,
    },

    #[error("error escribiendo salida")]
    EscribirSalida(#[from] io::Error),
}

/// Definicion declarativa de la CLI `rustgrep v3` usando `clap` v4.
#[derive(Debug, Clone, Parser)]
#[command(
    name = "rustgrep",
    version,
    about = "Buscador CLI de produccion en Rust 2024 con streaming BufReader"
)]
pub struct Cli {
    /// Busqueda insensible a mayusculas (lee RUSTGREP_IGNORE_CASE).
    #[arg(
        short = 'i',
        long = "ignore-case",
        env = VAR_IGNORAR_MAYUSCULAS,
        overrides_with = "case_sensitive",
        help = "Busqueda insensible a mayusculas (lee RUSTGREP_IGNORE_CASE)"
    )]
    pub ignore_case: bool,

    /// Fuerza busqueda sensible a mayusculas (gana sobre entorno).
    #[arg(
        short = 's',
        long = "case-sensitive",
        overrides_with = "ignore_case",
        help = "Fuerza busqueda sensible a mayusculas"
    )]
    pub case_sensitive: bool,

    /// Muestra el numero de linea en cada coincidencia.
    #[arg(
        short = 'n',
        long = "line-number",
        help = "Muestra el numero de linea en cada coincidencia"
    )]
    pub line_number: bool,

    /// Muestra unicamente el conteo total de coincidencias.
    #[arg(
        short = 'c',
        long = "count",
        help = "Muestra unicamente el conteo de coincidencias"
    )]
    pub count: bool,

    /// Emite un resumen estructurado por stderr.
    #[arg(
        short = 'm',
        long = "summary",
        help = "Emite un resumen estructurado por stderr"
    )]
    pub summary: bool,

    /// Patron de texto a buscar.
    #[arg(help = "Patron de texto a buscar")]
    pub patron: String,

    /// Archivos a inspeccionar (vacio o '-' lee desde stdin).
    #[arg(
        value_name = "ARCHIVO",
        help = "Archivos a inspeccionar (vacio o '-' lee de stdin)"
    )]
    pub archivos: Vec<PathBuf>,
}

impl Cli {
    /// Resuelve la sensibilidad final respetando el override `-s`.
    pub fn ignorar_mayusculas(&self) -> bool {
        self.ignore_case && !self.case_sensitive
    }
}

/// Resumen estructurado destinado exclusivamente a `stderr`.
#[derive(Debug, PartialEq, Eq)]
pub struct ResumenEjecucion {
    pub patron: String,
    pub fuentes: usize,
    pub ignorar_mayusculas: bool,
    pub total_lineas: usize,
    pub coincidencias: usize,
}

/// Busca `cli.patron` en streaming sobre cualquier lector `BufRead`.
///
/// Reutiliza un unico buffer `String` para procesar archivos gigantes en O(1) RAM.
pub fn buscar_en_lector<R: BufRead, WOut: Write>(
    mut lector: R,
    origen: &str,
    mostrar_origen: bool,
    cli: &Cli,
    stdout: &mut WOut,
) -> Result<(usize, usize), ErrorRustgrep> {
    if cli.patron.is_empty() {
        return Err(ErrorRustgrep::PatronVacio);
    }

    let ignorar = cli.ignorar_mayusculas();
    let patron_normalizado = ignorar.then(|| cli.patron.to_lowercase());

    let mut buffer = String::new();
    let mut total_lineas = 0usize;
    let mut coincidencias = 0usize;

    loop {
        buffer.clear();
        let leidos = lector
            .read_line(&mut buffer)
            .map_err(|source| ErrorRustgrep::LeerFlujo {
                origen: origen.to_string(),
                source,
            })?;
        if leidos == 0 {
            break;
        }

        total_lineas += 1;
        let linea = buffer.trim_end_matches(['\r', '\n']);
        let coincide = match &patron_normalizado {
            Some(p) => linea.to_lowercase().contains(p),
            None => linea.contains(&cli.patron),
        };

        if coincide {
            coincidencias += 1;
            if !cli.count {
                match (mostrar_origen, cli.line_number) {
                    (true, true) => writeln!(stdout, "{origen}:{total_lineas}:{linea}")?,
                    (true, false) => writeln!(stdout, "{origen}:{linea}")?,
                    (false, true) => writeln!(stdout, "{total_lineas}:{linea}")?,
                    (false, false) => writeln!(stdout, "{linea}")?,
                }
            }
        }
    }

    if cli.count {
        if mostrar_origen {
            writeln!(stdout, "{origen}:{coincidencias}")?;
        } else {
            writeln!(stdout, "{coincidencias}")?;
        }
    }

    Ok((total_lineas, coincidencias))
}

/// Formatea la linea estructurada de resumen destinada exclusivamente a `stderr`.
pub fn formatear_resumen(resumen: &ResumenEjecucion) -> String {
    let modo = if resumen.ignorar_mayusculas {
        "insensible"
    } else {
        "sensible"
    };
    format!(
        "[rustgrep] fuentes={} patron='{}' modo={} lineas={} coincidencias={}",
        resumen.fuentes,
        resumen.patron,
        modo,
        resumen.total_lineas,
        resumen.coincidencias
    )
}

/// Ejecuta `rustgrep` inyectando `stdin`, `stdout` y `stderr` (100% testeable en memoria).
pub fn run_with_io<RStdin: BufRead, WOut: Write, WErr: Write>(
    cli: &Cli,
    mut stdin: RStdin,
    stdout: &mut WOut,
    stderr: &mut WErr,
) -> Result<ResumenEjecucion, ErrorRustgrep> {
    if cli.patron.is_empty() {
        return Err(ErrorRustgrep::PatronVacio);
    }

    let mut total_lineas = 0usize;
    let mut total_coincidencias = 0usize;
    let fuentes;

    if cli.archivos.is_empty() {
        fuentes = 1;
        let (lin, hits) = buscar_en_lector(&mut stdin, "stdin", false, cli, stdout)?;
        total_lineas += lin;
        total_coincidencias += hits;
    } else {
        let mostrar_origen = cli.archivos.len() > 1;
        fuentes = cli.archivos.len();
        for ruta in &cli.archivos {
            let (lin, hits) = if ruta.as_os_str() == "-" {
                buscar_en_lector(&mut stdin, "stdin", mostrar_origen, cli, stdout)?
            } else {
                let archivo = File::open(ruta).map_err(|source| ErrorRustgrep::AbrirArchivo {
                    ruta: ruta.clone(),
                    source,
                })?;
                let lector = BufReader::new(archivo);
                let etiqueta = ruta.display().to_string();
                buscar_en_lector(lector, &etiqueta, mostrar_origen, cli, stdout)?
            };
            total_lineas += lin;
            total_coincidencias += hits;
        }
    }

    let resumen = ResumenEjecucion {
        patron: cli.patron.clone(),
        fuentes,
        ignorar_mayusculas: cli.ignorar_mayusculas(),
        total_lineas,
        coincidencias: total_coincidencias,
    };

    if cli.summary {
        writeln!(stderr, "{}", formatear_resumen(&resumen))?;
    }

    Ok(resumen)
}

/// Punto de entrada de produccion: delega en los flujos estandar con bloqueo.
pub fn run(cli: &Cli) -> Result<ResumenEjecucion, ErrorRustgrep> {
    let stdin = io::stdin().lock();
    let mut stdout = io::stdout().lock();
    let mut stderr = io::stderr().lock();
    run_with_io(cli, stdin, &mut stdout, &mut stderr)
}
