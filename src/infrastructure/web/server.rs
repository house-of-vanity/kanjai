use crate::infrastructure::web::{admin_handlers, app_state::AppState};
use axum::{
    routing::{get, post, put, delete},
    Router,
};
use tower_http::cors::CorsLayer;
use std::net::SocketAddr;

pub fn create_app(state: AppState) -> Router {
    Router::new()
        // Learning page
        .route("/", get(admin_handlers::learning_page))
        
        // Admin panel routes
        .route("/admin", get(admin_handlers::admin_page))
        .route("/admin/kanji/edit/:id", get(admin_handlers::kanji_edit_page))
        
        // API routes
        .route("/api/random-kanji", get(admin_handlers::random_kanji))
        .route("/api/kanji", get(admin_handlers::api_kanji_list))
        .route("/api/kanji/:id", put(admin_handlers::update_kanji))
        .route("/api/kanji/:id", delete(admin_handlers::delete_kanji))
        .route("/api/status", get(admin_handlers::api_status))
        .route("/api/config", post(admin_handlers::update_config))
        
        // Add CORS middleware
        .layer(CorsLayer::permissive())
        
        // Add shared state
        .with_state(state)
}

pub async fn start_server(app: Router, host: &str, port: u16) -> anyhow::Result<()> {
    let addr: SocketAddr = format!("{}:{}", host, port).parse()?;
    
    tracing::info!("🌐 Starting web server on http://{}:{}", host, port);
    tracing::info!("🎌 Learning interface available at: http://{}:{}/", host, port);
    tracing::info!("📋 Admin panel available at: http://{}:{}/admin", host, port);
    tracing::info!("🔌 API endpoints:");
    tracing::info!("   - GET /api/random-kanji");
    tracing::info!("   - GET /api/status");
    tracing::info!("   - GET /api/kanji");
    tracing::info!("   - PUT /api/kanji/:id");
    tracing::info!("   - DELETE /api/kanji/:id");
    tracing::info!("   - POST /api/config");
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    
    Ok(())
}