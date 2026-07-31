#[macro_use] extern crate rocket;

use rocket::serde::{Serialize, json::Json};

#[derive(Serialize)]
#[serde(crate = "rocket::serde")]
struct Usuario {
    id: u32,
    nombre: String,
    email: String,
    activo: bool,
}

#[get("/")]
fn index() -> &'static str {
    "Rocket funcionando 🚀"
}

#[get("/second/<id>")]
fn second(id: &str) -> String {
    format!("Response {}", id)
}

#[get("/usuario")]
fn obtener_usuario() -> Json<Usuario> {
    let usuario = Usuario {
        id: 1,
        nombre: "Antonio".to_string(),
        email: "antonio@example.com".to_string(),
        activo: true,
    };

    Json(usuario)
}

#[launch]
fn rocket() -> _ {
    // Variable de entorno
    dotenvy::dotenv().ok();
    rocket::build().mount("/", routes![index, second, obtener_usuario])
}

