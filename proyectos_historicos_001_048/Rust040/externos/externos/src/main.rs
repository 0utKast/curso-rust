use rand::{Rng, seq::SliceRandom};

fn main() {
    let mut rng = rand::thread_rng();
    let numero = rng.gen_range(1..=100);
    println!("Número aleatorio: {numero}");
    let v = vec![10, 20, 30];
    println!("Elemento aleatorio: {:?}", v.choose(&mut rng));
}













/*use rand::Rng; // Importa el trait Rng, que añade métodos a los generadores de números aleatorios

fn main() {
    // Crea un generador de números aleatorios específico del hilo actual
    let mut rng = rand::thread_rng();
    let numero = rng.gen_range(1..=100); // Usa el trait Rng para acceder a gen_range
    println!("Número aleatorio: {numero}");
}*/