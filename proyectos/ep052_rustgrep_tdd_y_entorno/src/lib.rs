use std::env;
use std::error::Error;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

/// Nombre oficial de la variable de entorno para controlar mayusculas.
pub const VAR_IGNORAR_MAYUSCULAS: &str = "RUSTGREP_IGNORE_CASE";

/// Errores tipados al analizar argumentos CLI o variables de entorno.
#[derive(Debug, PartialEq, Eq)]
pub enum ErrorCli {
    FaltanArgumentos,
    FlagDesconocido(String),
    ArgumentosSobrantes(Vec<String>),
    PatronVacio,
    VariableEntornoInvalida {
        nombre: &'static str,
        valor: String,
    },
}

impl fmt::Display for ErrorCli {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FaltanArgumentos => {
                write!(f, "se requieren al menos un patron y una ruta de archivo")
            }
            Self::FlagDesconocido(flag) => {
                write!(f, "flag desconocido: '{flag}'")
            }
            Self::ArgumentosSobrantes(extra) => {
                write!(f, "argumentos posicionales sobrantes: {}", extra.join(", "))
            }
            Self::PatronVacio => write!(f, "el patron de busqueda no puede estar vacio"),
            Self::VariableEntornoInvalida { nombre, valor } => {
                write!(
                    f,
                    "valor invalido en {nombre}='{valor}' (usa 1/true/yes/si o 0/false/no)"
                )
            }
        }
    }
}

impl Error for ErrorCli {}

/// Interpreta el valor textual de una variable booleana de entorno.
///
/// Evita el error clasico de usar `.is_ok()` (donde `"0"` o `"false"` activarian
/// el flag por error) validando explicitamente los valores permitidos.
pub fn interpretar_booleano_entorno(valor: &str) -> Result<bool, ErrorCli> {
    match valor.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "si" => Ok(true),
        "" | "0" | "false" | "no" => Ok(false),
        _ => Err(ErrorCli::VariableEntornoInvalida {
            nombre: VAR_IGNORAR_MAYUSCULAS,
            valor: valor.to_string(),
        }),
    }
}

/// Configuracion validada de ejecucion para `rustgrep`.
#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub patron: String,
    pub ruta_archivo: PathBuf,
    pub ignorar_mayusculas: bool,
    pub mostrar_numeros: bool,
    pub solo_conteo: bool,
    pub mostrar_resumen: bool,
}

impl Config {
    /// Construye `Config` leyendo `RUSTGREP_IGNORE_CASE` del entorno real.
    pub fn build(args: &[String]) -> Result<Self, ErrorCli> {
        let valor_entorno = match env::var(VAR_IGNORAR_MAYUSCULAS) {
            Ok(valor) => Some(valor),
            Err(env::VarError::NotPresent) => None,
            Err(env::VarError::NotUnicode(_)) => {
                return Err(ErrorCli::VariableEntornoInvalida {
                    nombre: VAR_IGNORAR_MAYUSCULAS,
                    valor: "<no-utf8>".to_string(),
                });
            }
        };
        Self::build_with_env(args, valor_entorno.as_deref())
    }

    /// Construye `Config` recibiendo el entorno inyectado (100% testeable y sin `unsafe`).
    ///
    /// Precedencia: CLI (`-i`/`-s`) > variable de entorno > `false`.
    pub fn build_with_env(args: &[String], valor_entorno: Option<&str>) -> Result<Self, ErrorCli> {
        let mut cli_ignore_case: Option<bool> = None;
        let mut mostrar_numeros = false;
        let mut solo_conteo = false;
        let mut mostrar_resumen = false;
        let mut solo_posicionales = false;
        let mut posicionales: Vec<String> = Vec::new();

        for arg in args.get(1..).unwrap_or(&[]) {
            if !solo_posicionales && arg == "--" {
                solo_posicionales = true;
                continue;
            }

            if !solo_posicionales && arg.starts_with('-') && arg != "-" {
                match arg.as_str() {
                    "-i" | "--ignore-case" => cli_ignore_case = Some(true),
                    "-s" | "--case-sensitive" => cli_ignore_case = Some(false),
                    "-n" | "--line-number" => mostrar_numeros = true,
                    "-c" | "--count" => solo_conteo = true,
                    "-m" | "--summary" => mostrar_resumen = true,
                    _ => return Err(ErrorCli::FlagDesconocido(arg.clone())),
                }
            } else {
                posicionales.push(arg.clone());
            }
        }

        if posicionales.len() < 2 {
            return Err(ErrorCli::FaltanArgumentos);
        }
        if posicionales.len() > 2 {
            return Err(ErrorCli::ArgumentosSobrantes(posicionales.split_off(2)));
        }

        let mut iter = posicionales.into_iter();
        let patron = iter.next().unwrap_or_default();
        let ruta = iter.next().unwrap_or_default();

        if patron.is_empty() {
            return Err(ErrorCli::PatronVacio);
        }

        let ignorar_mayusculas = match cli_ignore_case {
            Some(valor_cli) => valor_cli,
            None => match valor_entorno {
                Some(raw) => interpretar_booleano_entorno(raw)?,
                None => false,
            },
        };

        Ok(Self {
            patron,
            ruta_archivo: PathBuf::from(ruta),
            ignorar_mayusculas,
            mostrar_numeros,
            solo_conteo,
            mostrar_resumen,
        })
    }
}

/// Coincidencia *zero-copy*: presta directamente el slice de la linea original.
#[derive(Debug, PartialEq, Eq)]
pub struct Coincidencia<'a> {
    pub numero_linea: usize,
    pub texto: &'a str,
}

/// Resumen estructurado para emitir diagnosticos por `stderr`.
#[derive(Debug, PartialEq, Eq)]
pub struct ResumenEjecucion {
    pub patron: String,
    pub ruta_archivo: PathBuf,
    pub ignorar_mayusculas: bool,
    pub total_lineas: usize,
    pub coincidencias: usize,
}

/// Busca `patron` dentro de `contenido` devolviendo referencias prestadas.
pub fn buscar<'a>(
    patron: &str,
    contenido: &'a str,
    ignorar_mayusculas: bool,
) -> Vec<Coincidencia<'a>> {
    if patron.is_empty() {
        return Vec::new();
    }

    let patron_normalizado = if ignorar_mayusculas {
        Some(patron.to_lowercase())
    } else {
        None
    };

    let mut resultados = Vec::new();
    for (indice, linea) in contenido.lines().enumerate() {
        let coincide = match &patron_normalizado {
            Some(p) => linea.to_lowercase().contains(p),
            None => linea.contains(patron),
        };
        if coincide {
            resultados.push(Coincidencia {
                numero_linea: indice + 1,
                texto: linea,
            });
        }
    }
    resultados
}

/// Formatea la salida de datos destinada a `stdout`.
pub fn formatear_salida(coincidencias: &[Coincidencia<'_>], config: &Config) -> String {
    if config.solo_conteo {
        return coincidencias.len().to_string();
    }

    let mut lineas = Vec::with_capacity(coincidencias.len());
    for item in coincidencias {
        if config.mostrar_numeros {
            lineas.push(format!("{}:{}", item.numero_linea, item.texto));
        } else {
            lineas.push(item.texto.to_string());
        }
    }
    lineas.join("\n")
}

/// Formatea el resumen de diagnostico destinado exclusivamente a `stderr`.
pub fn formatear_resumen(resumen: &ResumenEjecucion) -> String {
    let modo = if resumen.ignorar_mayusculas {
        "insensible"
    } else {
        "sensible"
    };
    format!(
        "[rustgrep] archivo={} patron='{}' modo={} lineas={} coincidencias={}",
        resumen.ruta_archivo.display(),
        resumen.patron,
        modo,
        resumen.total_lineas,
        resumen.coincidencias
    )
}

/// Ejecuta la busqueda escribiendo datos en `stdout` y diagnosticos en `stderr`.
///
/// Al inyectar cualquier tipo que implemente `io::Write`, los tests pueden
/// capturar ambos flujos en memoria (`Vec<u8>`) sin lanzar subprocesos.
pub fn run_with_writers<WOut: Write, WErr: Write>(
    config: &Config,
    stdout: &mut WOut,
    stderr: &mut WErr,
) -> Result<ResumenEjecucion, Box<dyn Error>> {
    let contenido = fs::read_to_string(&config.ruta_archivo)?;
    let coincidencias = buscar(&config.patron, &contenido, config.ignorar_mayusculas);

    if config.solo_conteo || !coincidencias.is_empty() {
        writeln!(stdout, "{}", formatear_salida(&coincidencias, config))?;
    }

    let resumen = ResumenEjecucion {
        patron: config.patron.clone(),
        ruta_archivo: config.ruta_archivo.clone(),
        ignorar_mayusculas: config.ignorar_mayusculas,
        total_lineas: contenido.lines().count(),
        coincidencias: coincidencias.len(),
    };

    if config.mostrar_resumen {
        writeln!(stderr, "{}", formatear_resumen(&resumen))?;
    }

    Ok(resumen)
}

/// Punto de entrada de produccion: delega en los flujos reales `stdout` y `stderr`.
pub fn run(config: &Config) -> Result<ResumenEjecucion, Box<dyn Error>> {
    let mut out = io::stdout().lock();
    let mut err = io::stderr().lock();
    run_with_writers(config, &mut out, &mut err)
}
