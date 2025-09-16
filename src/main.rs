mod models;
mod database;
mod auth;
mod handlers;

use actix_web::{web, App, HttpServer, middleware::Logger};
use dotenv::dotenv;
use std::env;
use database::Database;
use auth::Auth;
use handlers::AppState;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load environment variables
    dotenv().ok();
    
    // Initialize logger
    env_logger::init();

    // Get configuration from environment
    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:database.db".to_string());
    
    let jwt_secret = env::var("JWT_SECRET")
        .unwrap_or_else(|_| "your_super_secret_jwt_key_here".to_string());

    // Initialize database
    let database = Database::new(&database_url)
        .await
        .expect("Failed to connect to database");

    // Initialize authentication
    let auth = Auth::new(jwt_secret);

    // Create application state
    let app_state = web::Data::new(AppState {
        db: database,
        auth,
    });

    println!("🚀 Server starting on http://127.0.0.1:8080");

    // Start HTTP server
    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .wrap(Logger::default())
            .service(
                web::scope("/api")
                    .route("/register", web::post().to(handlers::register))
                    .route("/login", web::post().to(handlers::login))
                    .route("/balance", web::get().to(handlers::get_balance))
                    .route("/buy", web::post().to(handlers::buy))
                    .route("/sell", web::post().to(handlers::sell))
            )
            // Health check endpoint
            .route("/health", web::get().to(|| async { "OK" }))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
