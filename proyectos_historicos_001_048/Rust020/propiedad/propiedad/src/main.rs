fn main() {
    {
        // "a" no es válido aquí, ya que aún no ha sido declarado
        let a = "propiedad"; // "a" es válido desde este punto en adelante

        println!("{}", a); // Se usa "a" dentro de su ámbito
    } // Este ámbito ha terminado, y "a" ya no es válido
}
