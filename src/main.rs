mod db;
mod handlers;
mod models;

use actix_files as fs;
use actix_web::{web, App, HttpServer};
use sqlx::postgres::PgPoolOptions;
use std::env;
use tera::Tera;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let port: u16 = env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse()
        .expect("PORT must be a valid number");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to database");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    db::seed_contacts(&pool)
        .await
        .expect("Failed to seed contacts");

    let tera = Tera::new("templates/**/*").expect("Failed to initialize Tera templates");

    println!("Server starting on 0.0.0.0:{}", port);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(tera.clone()))
            // HTML routes
            .route("/", web::get().to(handlers::index))
            .route("/contacts/new", web::get().to(handlers::new_form))
            .route("/contacts", web::post().to(handlers::create))
            .route("/contacts/{id}", web::get().to(handlers::show))
            .route("/contacts/{id}/edit", web::get().to(handlers::edit_form))
            .route("/contacts/{id}/edit", web::post().to(handlers::update))
            .route("/contacts/{id}/delete", web::post().to(handlers::delete))
            // API routes
            .route("/api/contacts", web::get().to(handlers::api_list))
            .route("/api/contacts", web::post().to(handlers::api_create))
            .route("/api/contacts/{id}", web::get().to(handlers::api_get))
            .route("/api/contacts/{id}", web::put().to(handlers::api_update))
            .route("/api/contacts/{id}", web::delete().to(handlers::api_delete))
            // Health check
            .route("/healthz", web::get().to(handlers::healthz))
            // Static files
            .service(fs::Files::new("/static", "static").show_files_listing())
    })
    .bind(format!("0.0.0.0:{}", port))?
    .run()
    .await
}
