fn main() {
    let texto = "  ¡Rust es genial, realmente genial!  ";

    // Primero usamos trim() para quitar los espacios al inicio y final
    let texto_limpio = texto.trim();

    // Verificamos si la palabra 'genial' está en el texto usando contains()
    if texto_limpio.contains("genial") {
        println!("¡La palabra 'genial' está en la frase!");
    }

    // Usamos replace() para sustituir 'genial' por 'fantástico'
    let texto_modificado = texto_limpio.replace("genial", "fantástico");

    // Finalmente, usamos to_uppercase() para convertir el resultado a mayúsculas
    let resultado_final = texto_modificado.to_uppercase();

    println!("Texto original: '{}'", texto);
    println!("Texto modificado: '¡{}!'", resultado_final);
}

































/*// Añadir dependencia en Cargo.toml: unicode-segmentation = "1.10.1"
use unicode_segmentation::UnicodeSegmentation;

fn main() {
    let palabra = "chico";
    let otra_palabra = "árbol"; // la 'á' aquí está formada por 'a' + '´'

    println!("Iterando por graphemes ('chico'):");
    for g in palabra.graphemes(true) {
        println!("{}", g);
    }

    println!("Iterando por graphemes ('árbol'):");
    for g in otra_palabra.graphemes(true) {
        println!("{}", g);
    }
}*/

























/*fn main() {
    let palabra = "compañía";

    println!("Iterando por caracteres (chars):");
    for c in palabra.chars() {
        println!("{}", c);
    }

    println!("Iterando por bytes (bytes):");
    for b in palabra.bytes() {
        println!("{}", b);
    }
}*/








/*fn main() {
    let palabra = "compañía";

    // Intentamos un slice incorrecto que corta en medio del carácter 'ñ'
    let slice_incorrecto = &palabra[0..6];

    println!("Slice incorrecto: {}", slice_incorrecto);
}*/



















/*fn main() {
    let palabra = "compañía";

    // La 'ñ' ocupa 2 bytes en UTF-8. Tomamos un slice que incluye hasta la 'ñ'
    let slice_seguro = &palabra[0..7];

    println!("Slice correcto: {}", slice_seguro);
}*/





















/*fn main() {
    let saludo = String::from("Hola");
    
    // Intentamos acceder al primer carácter usando índice numérico
     let h = saludo[0];  // Esto genera un error de compilación

    println!("{}", saludo);
}*/


















/*fn main() {
    let s1 = String::from("Hola, ");
    let s2 = String::from("mundo");

    // Usamos la macro format! para concatenar manteniendo la propiedad de s1 y s2
    let saludo_formateado = format!("{}{}", s1, s2);

    println!("{}", saludo_formateado);
}*/




















/*fn main() {
    let s1 = String::from("Hola, ");
    let s2 = String::from("mundo");

    // Usamos el operador + para concatenar. 
    // s1 pierde su propiedad aquí, pasando a la nueva cadena "saludo".
    let saludo = s1 + &s2;

    println!("{}", saludo);
}*/




















/*fn main() {
    // Creamos una cadena mutable vacía
    let mut saludo = String::new();

    // Añadimos primero la exclamación de apertura (carácter multibyte)
    saludo.push('¡');  // Ocupa 2 bytes en UTF-8

    // Ahora añadimos el texto "Hola, mundo" usando push_str
    saludo.push_str("Hola, mundo");

    // Finalmente, añadimos la exclamación de cierre convencional
    saludo.push('!');

    // Mostramos el resultado final en pantalla
    println!("{}", saludo);
}*/


















/*fn main() {
    let espanol = String::from("Hola");                // 4 bytes
    let ruso = String::from("Привет");                 // 12 bytes (2 bytes por carácter)
    let japones = String::from("こんにちは");            // 15 bytes (3 bytes por carácter)
    let arabe = String::from("مرحبا");                 // 10 bytes (aprox. 2 bytes por carácter)
    let emojis = String::from("😊🌍🚀");                // 12 bytes (cada emoji ocupa 4 bytes)
    let simbolos = String::from("©®✓");                // 6 bytes (cada símbolo ocupa 2 bytes)

    println!("'{}' ocupa {} bytes.", espanol, espanol.len());
    println!("'{}' ocupa {} bytes.", ruso, ruso.len());
    println!("'{}' ocupa {} bytes.", japones, japones.len());
    println!("'{}' ocupa {} bytes.", arabe, arabe.len());
    println!("'{}' ocupa {} bytes.", emojis, emojis.len());
    println!("'{}' ocupa {} bytes.", simbolos, simbolos.len());
}*/






















/*fn main() {
    // Crear una cadena vacía, inicialmente sin contenido
    let vacio = String::new();

    // Crear una cadena desde un literal, adquiriendo propiedad del contenido
    let saludo = String::from("Hola");

    // Crear una cadena usando el método .to_string(), desde un literal &str
    let saludo2 = "Hola".to_string();

    // Imprimimos para comprobar los resultados visualmente
    println!("Cadena vacía: '{}'", vacio);
    println!("Cadena con from(): '{}'", saludo);
    println!("Cadena con to_string(): '{}'", saludo2);
}*/









/*fn main() {
    let saludo_espanol = "Hola";           // 4 caracteres, 4 bytes
    let saludo_ruso = "Здравствуйте";      // 12 caracteres, pero 24 bytes
    let saludo_japones = "こんにちは";        // 5 caracteres, 15 bytes

    println!("'{}' ocupa {} bytes.", saludo_espanol, saludo_espanol.len());
    println!("'{}' ocupa {} bytes.", saludo_ruso, saludo_ruso.len());
    println!("'{}' ocupa {} bytes.", saludo_japones, saludo_japones.len());
}*/





















/*fn main() {
    // Esto es un slice de cadena (&str): inmutable, referencia a un literal
    let cadena_literal: &str = "Hola";
    
    // Esto es un String: mutable, con propiedad de sus datos
    let mut cadena_mutable = String::from("Hola");
    
    // Podemos modificar el String, ya que es mutable
    cadena_mutable.push_str(", mundo!");

    println!("&str: {}", cadena_literal);
    println!("String: {}", cadena_mutable);
}*/






