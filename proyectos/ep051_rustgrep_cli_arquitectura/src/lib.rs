use std::error::Error;
use std::fmt;
use std::fs;
use std::path::PathBuf;

/// Errores tipados al analizar argumentos de linea de comandos en `rustgrep`.
#[derive(Debug, PartialEq, Eq)]
pub enum ErrorCli {
    FaltanArgumentos,
    FlagDesconocido(String),
    ArgumentosSobrantes(Vec<String>),
    PatronVacio,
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
        }
    }
}

impl Error for ErrorCli {}

/// Configuracion validada de ejecucion para `rustgrep`.
#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub patron: String,
    pub ruta_archivo: PathBuf,
    pub ignorar_mayusculas: bool,
    pub mostrar_numeros: bool,
    pub solo_conteo: bool,
}

impl Config {
    /// Construye y valida `Config` a partir de `env::args().collect()`.
    ///
    /// Soporta los flags `-i`/`--ignore-case`, `-n`/`--line-number`,
    /// `-c`/`--count` y el separador `--` para patrones que empiezan por `-`.
    pub fn build(args: &[String]) -> Result<Self, ErrorCli> {
        let mut ignorar_mayusculas = false;
        let mut mostrar_numeros = false;
        let mut solo_conteo = false;
        let mut solo_posicionales = false;
        let mut posicionales: Vec<String> = Vec::new();

        for arg in args.get(1..).unwrap_or(&[]) {
            if !solo_posicionales && arg == "--" {
                solo_posicionales = true;
                continue;
            }

            if !solo_posicionales && arg.starts_with('-') && arg != "-" {
                match arg.as_str() {
                    "-i" | "--ignore-case" => ignorar_mayusculas = true,
                    "-n" | "--line-number" => mostrar_numeros = true,
                    "-c" | "--count" => solo_conteo = true,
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

        Ok(Self {
            patron,
            ruta_archivo: PathBuf::from(ruta),
            ignorar_mayusculas,
            mostrar_numeros,
            solo_conteo,
        })
    }
}

/// Coincidencia *zero-copy*: presta directamente el slice de la linea original.
#[derive(Debug, PartialEq, Eq)]
pub struct Coincidencia<'a> {
    pub numero_linea: usize,
    pub texto: &'a str,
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

/// Formatea el resultado respetando `solo_conteo` y `mostrar_numeros`.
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

/// Orquesta lectura del archivo, busqueda y salida por `stdout`.
pub fn run(config: &Config) -> Result<usize, Box<dyn Error>> {
    let contenido = fs::read_to_string(&config.ruta_archivo)?;
    let coincidencias = buscar(&config.patron, &contenido, config.ignorar_mayusculas);

    if config.solo_conteo || !coincidencias.is_empty() {
        println!("{}", formatear_salida(&coincidencias, config));
    }

    Ok(coincidencias.len())
}
