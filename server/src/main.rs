use std::{
    fs::{self, File},
    net::SocketAddr,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
};
use tokio::net::TcpListener;

#[cfg(feature = "bundle-frontend")]
use rust_embed::Embed;
use tracing::{error, info};
use twenty_48::StatsHistory;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    env_logger::init();

    let state = AppState::from_env();
    let address = state.address.parse::<SocketAddr>().unwrap();
    let state = Arc::new(Mutex::new(state));

    let app = Router::new()
        .route("/", get(index_handler))
        .route("/api/scoreboard", post(post_scoreboard))
        .route("/static/{*file}", get(static_handler))
        .with_state(state);

    info!("Starting 2048 server on {}", address);

    axum::serve(
        TcpListener::bind(address).await.unwrap(),
        app.into_make_service(),
    )
    .await
    .unwrap();
}

struct AppState {
    data_dir: PathBuf,
    history: StatsHistory,
    password: String,
    address: String,
}

impl AppState {
    fn from_env() -> Self {
        let data_dir = PathBuf::from(std::env::var("2048_DATA_DIR").unwrap());
        let password = std::env::var("2048_PASSWORD").unwrap();
        let address = std::env::var("2048_ADDR").unwrap();

        let history_path = data_dir.join("stats_history.json");
        let history = if history_path.exists() {
            if let Ok(f) = File::open(history_path) {
                serde_json::from_reader(f).unwrap_or_default()
            } else {
                StatsHistory::default()
            }
        } else {
            StatsHistory::default()
        };

        AppState {
            data_dir,
            history,
            password,
            address,
        }
    }
}

// keep in sync with struct in yew/src/main.rs
// if there are many more things like this, probably split into a shared crate
#[derive(serde::Deserialize)]
struct PostScoreboardRequest {
    password: String,
    scoreboard: StatsHistory,
}

async fn post_scoreboard(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(h): Json<PostScoreboardRequest>,
) -> impl IntoResponse {
    let mut state = state.lock().unwrap();

    if state.password != h.password {
        return StatusCode::UNAUTHORIZED.into_response();
    }

    info!(
        "Received scoreboard update with {} games",
        h.scoreboard.0.len()
    );

    if state.history.incorperate(h.scoreboard) {
        let history_path = state.data_dir.join("stats_history.json.new");
        match File::create(&history_path) {
            Ok(f) => {
                if let Err(e) = serde_json::to_writer_pretty(f, &state.history) {
                    error!("Failed to write updated scoreboard: {e}");
                    return StatusCode::INTERNAL_SERVER_ERROR.into_response();
                }
                if let Err(e) = fs::rename(history_path, state.data_dir.join("stats_history.json"))
                {
                    error!("Failed to rename updated scoreboard: {e}");
                    return StatusCode::INTERNAL_SERVER_ERROR.into_response();
                } else {
                    info!("Updated scoreboard");
                }
            }
            Err(e) => {
                error!("Failed to create updated scoreboard file: {e}");
                return StatusCode::INTERNAL_SERVER_ERROR.into_response();
            }
        }
    }

    Json(&state.history).into_response()
}

async fn index_handler() -> impl IntoResponse {
    static_handler(Path("index.html".to_string())).await
}

#[cfg(feature = "bundle-frontend")]
#[derive(Embed)]
#[folder = "../deploy"]
struct Frontend;

async fn static_handler(Path(_path): Path<String>) -> impl IntoResponse {
    #[cfg(feature = "bundle-frontend")]
    {
        use axum::{body::Body, http::Response};

        pub struct StaticFile<T>(pub T);

        impl<T> IntoResponse for StaticFile<T>
        where
            T: Into<String>,
        {
            fn into_response(self) -> Response<Body> {
                let path = self.0.into();

                match Frontend::get(path.as_str()) {
                    Some(content) => {
                        use axum::http::header;

                        let mime = mime_guess::from_path(path).first_or_octet_stream();
                        ([(header::CONTENT_TYPE, mime.as_ref())], content.data).into_response()
                    }
                    None => (StatusCode::NOT_FOUND, "404 Not Found").into_response(),
                }
            }
        }
        StaticFile(_path)
    }
    #[cfg(not(feature = "bundle-frontend"))]
    {
        StatusCode::NOT_FOUND
    }
}
