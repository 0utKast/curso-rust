#[derive(Debug)]
enum Message {
    Ping,
    Text(String),
    Photo(String),
    FriendRequest(String),
}

fn main() {
    let m1 = Message::Ping;
    let m2 = Message::Text(String::from("¡Hola, mundo!"));
    let m3 = Message::Photo(String::from("vacaciones.png"));
    let m4 = Message::FriendRequest(String::from("alice123"));

    // Uso explícito del trait Debug
    println!("🔍 Debug info (println): {:?}", m2);

    // Uso con dbg!(), que imprime a stderr con contexto de línea
    dbg!(&m3);

    process_message(m1);
    process_message(m2);
    process_message(m3);
    process_message(m4);
}

fn process_message(msg: Message) {
    match msg {
        Message::Ping => {
            println!("🏓 Recibido: Ping");
        }
        Message::Text(content) => {
            println!("💬 Nuevo mensaje de texto: {}", content);
        }
        Message::Photo(filename) => {
            println!("🖼️ Foto recibida: archivo '{}'", filename);
        }
        Message::FriendRequest(user) => {
            println!("👥 Solicitud de amistad de: {}", user);
        }
    }
}

/*#[derive(Debug)]
enum Message {
    Ping,
    Text(String),
    Photo(String),
    FriendRequest(String),
}

fn main() {
    let m1 = Message::Ping;
    let m2 = Message::Text(String::from("¡Hola, mundo!"));
    let m3 = Message::Photo(String::from("vacaciones.png"));
    let m4 = Message::FriendRequest(String::from("alice123"));

    process_message(m1);
    process_message(m2);
    process_message(m3);
    process_message(m4);
}

fn process_message(msg: Message) {
    match msg {
        Message::Ping => {
            println!("🏓 Recibido: Ping");
        }
        Message::Text(content) => {
            println!("💬 Nuevo mensaje de texto: {}", content);
        }
        Message::Photo(filename) => {
            println!("🖼️ Foto recibida: archivo '{}'", filename);
        }
        Message::FriendRequest(user) => {
            println!("👥 Solicitud de amistad de: {}", user);
        }
    }
}*/

/*enum Fruta {
    Manzana,
    Platano,
    Naranja,
    Uva,
}

fn main() {
    let f1 = Fruta::Manzana;
    let f2 = Fruta::Platano;
    let f3 = Fruta::Naranja;
    let f4 = Fruta::Uva;

    println!("Calorías de una manzana: {} kcal", calorias(f1));
    println!("Calorías de un plátano: {} kcal", calorias(f2));
    println!("Calorías de una naranja: {} kcal", calorias(f3));
    println!("Calorías de una uva: {} kcal", calorias(f4));
}

fn calorias(fruta: Fruta) -> u32 {
    match fruta {
        Fruta::Manzana => {
            println!("Una manzana al día mantiene al doctor en la lejanía.");
            95
        }
        Fruta::Platano => 105,
        Fruta::Naranja => 62,
        Fruta::Uva => 3,
    }
}*/

/*enum Fruta {
    Manzana,
    Platano,
    Naranja,
    Uva,
}

fn main() {
    let f1 = Fruta::Manzana;
    let f2 = Fruta::Platano;
    let f3 = Fruta::Naranja;
    let f4 = Fruta::Uva;

    println!("Calorías de una manzana: {} kcal", calorias(f1));
    println!("Calorías de un plátano: {} kcal", calorias(f2));
    println!("Calorías de una naranja: {} kcal", calorias(f3));
    println!("Calorías de una uva: {} kcal", calorias(f4));
}

fn calorias(fruta: Fruta) -> u32 {
    match fruta {
        Fruta::Manzana => 95,
        Fruta::Platano => 105,
        Fruta::Naranja => 62,
        Fruta::Uva => 3, // por unidad
    }
}*/

/*fn caloriasb(fruta: Fruta) -> u32 {
    match fruta {
        Fruta::Manzana => {
            println!("Una manzana al día mantiene al doctor en la lejanía.");
            95
        }
        Fruta::Platano => 105,
        Fruta::Naranja => 62,
        Fruta::Uva => 3,
    }
}*/
