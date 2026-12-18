use std::cell::Cell;
use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::ops::{Add, AddAssign, Deref, Index, Mul, Neg, Sub};

/// 1) Trait propio para demostrar cláusulas `where` e implementaciones blanket.
pub trait ResumenTecnico {
    fn ficha_tecnica(&self) -> String;
}

/// Blanket implementation: todo tipo `T` que implemente `Display + Debug`
/// obtiene automáticamente `ResumenTecnico` sin escribir `impl` repetidos.
impl<T> ResumenTecnico for T
where
    T: fmt::Display + fmt::Debug,
{
    fn ficha_tecnica(&self) -> String {
        format!("Display=[{}] | Debug=[{:?}]", self, self)
    }
}

/// 2) RAII determinista con `Drop`: se ejecuta al salir de ámbito o con `mem::drop`.
#[derive(Debug)]
pub struct GuardiaRecurso {
    pub nombre: String,
    pub activo: bool,
}

impl GuardiaRecurso {
    pub fn adquirir(nombre: &str) -> Self {
        Self {
            nombre: nombre.to_string(),
            activo: true,
        }
    }
}

impl Drop for GuardiaRecurso {
    fn drop(&mut self) {
        self.activo = false;
        println!("  [Drop] Liberando recurso '{}'", self.nombre);
    }
}

/// Contador determinista en tests para comprobar orden LIFO y `std::mem::drop`.
pub struct GuardiaContador<'a> {
    pub id: usize,
    pub contador: &'a Cell<usize>,
}

impl Drop for GuardiaContador<'_> {
    fn drop(&mut self) {
        self.contador.set(self.contador.get() + 1);
    }
}

/// 3) Newtype de texto con `Deref<Target = str>` y coerción automática `&TextoSeguro -> &str`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextoSeguro(String);

impl TextoSeguro {
    pub fn nuevo(texto: impl Into<String>) -> Self {
        Self(texto.into())
    }
}

impl Deref for TextoSeguro {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl AsRef<str> for TextoSeguro {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// Gracias a *Deref Coercion*, acepta `&TextoSeguro`, `&String` o `&str` sin copias.
pub fn longitud_sin_espacios(s: &str) -> usize {
    s.chars().filter(|c| !c.is_whitespace()).count()
}

/// 4) Conversiones infalibles (`From`/`Into`) y falibles (`TryFrom`/`TryInto`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PuertoRed(u16);

impl PuertoRed {
    pub fn puerto(self) -> u16 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorPuerto {
    PuertoCero,
    FueraDeRango(u32),
}

impl fmt::Display for ErrorPuerto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PuertoCero => write!(f, "el puerto 0 esta reservado"),
            Self::FueraDeRango(n) => write!(f, "puerto {n} fuera de rango (1..=65535)"),
        }
    }
}

impl Error for ErrorPuerto {}

impl From<u16> for PuertoRed {
    fn from(valor: u16) -> Self {
        Self(valor)
    }
}

impl TryFrom<u32> for PuertoRed {
    type Error = ErrorPuerto;

    fn try_from(valor: u32) -> Result<Self, Self::Error> {
        if valor == 0 {
            return Err(ErrorPuerto::PuertoCero);
        }
        let p = u16::try_from(valor).map_err(|_| ErrorPuerto::FueraDeRango(valor))?;
        Ok(Self(p))
    }
}

/// 5) `AsRef<str>` para aceptar cualquier vista prestada de texto con 0 asignaciones.
pub fn contar_palabras<S: AsRef<str>>(texto: S) -> usize {
    texto.as_ref().split_whitespace().count()
}

/// `HashMap::get` usa `Borrow<Q>` internamente: consultar con `&str` sin crear un `String`.
pub fn buscar_alias(tabla: &HashMap<String, u16>, clave: &str) -> Option<u16> {
    tabla.get(clave).copied()
}

/// Desafío 050: Vector 2D matemático (`Copy` + operadores `std::ops` + conversiones).
///
/// Nota IEEE 754: `f64` implementa `PartialEq` pero NO `Eq`, porque `NaN != NaN`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vec2D {
    pub x: f64,
    pub y: f64,
}

impl Vec2D {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn magnitud(self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn producto_punto(self, otro: Self) -> f64 {
        self.x * otro.x + self.y * otro.y
    }
}

impl Add for Vec2D {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Vec2D {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Mul<f64> for Vec2D {
    type Output = Self;

    fn mul(self, escalar: f64) -> Self::Output {
        Self::new(self.x * escalar, self.y * escalar)
    }
}

/// Simetría conmutativa: permite escribir `2.5 * vector` además de `vector * 2.5`.
impl Mul<Vec2D> for f64 {
    type Output = Vec2D;

    fn mul(self, vector: Vec2D) -> Self::Output {
        Vec2D::new(self * vector.x, self * vector.y)
    }
}

impl Neg for Vec2D {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::new(-self.x, -self.y)
    }
}

impl AddAssign for Vec2D {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Index<usize> for Vec2D {
    type Output = f64;

    fn index(&self, idx: usize) -> &Self::Output {
        match idx {
            0 => &self.x,
            1 => &self.y,
            _ => panic!("indice fuera de rango en Vec2D: {idx}"),
        }
    }
}

impl fmt::Display for Vec2D {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({:.2}, {:.2})", self.x, self.y)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorVec2D {
    FormatoInvalido,
    NumeroInvalido(String),
}

impl fmt::Display for ErrorVec2D {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FormatoInvalido => write!(f, "formato esperado: \"x, y\""),
            Self::NumeroInvalido(txt) => write!(f, "componente no numerica: '{txt}'"),
        }
    }
}

impl Error for ErrorVec2D {}

impl From<(f64, f64)> for Vec2D {
    fn from((x, y): (f64, f64)) -> Self {
        Self::new(x, y)
    }
}

impl From<[f64; 2]> for Vec2D {
    fn from([x, y]: [f64; 2]) -> Self {
        Self::new(x, y)
    }
}

impl TryFrom<&str> for Vec2D {
    type Error = ErrorVec2D;

    fn try_from(entrada: &str) -> Result<Self, Self::Error> {
        let (sx, sy) = entrada.split_once(',').ok_or(ErrorVec2D::FormatoInvalido)?;
        let x = sx
            .trim()
            .parse::<f64>()
            .map_err(|_| ErrorVec2D::NumeroInvalido(sx.trim().to_string()))?;
        let y = sy
            .trim()
            .parse::<f64>()
            .map_err(|_| ErrorVec2D::NumeroInvalido(sy.trim().to_string()))?;
        Ok(Self::new(x, y))
    }
}

/// API ergonómica: acepta `(f64, f64)`, `[f64; 2]` o `Vec2D` gracias a `Into<Vec2D>`.
pub fn integrar_movimiento<V: Into<Vec2D>>(posicion: V, velocidad: V, dt: f64) -> Vec2D {
    posicion.into() + velocidad.into() * dt
}
