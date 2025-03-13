use axum::{
    routing::{get, post},
    http::StatusCode,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use rand::Rng;

#[tokio::main]
async fn main() {
    // initialize tracing
    tracing_subscriber::fmt::init();

    // build our application with a route
    let app = Router::new()
        // `GET /` goes to `root`
        .route("/", get(root))
        // `POST /users` goes to `create_user`
        .route("/users", post(create_user))
        .route("/cpu", get(cpu_intensive_task));

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}



async fn process_cpu() -> String {
    let mut s = String::new();
    let mut rng = rand::thread_rng();
    for _ in 0..300000 {
        s.push((rng.gen_range(0..26) + 97) as u8 as char);
    }
    let s = s.as_bytes();
    let mut matches = 0;
    for i in 0..s.len() {
        for j in i + 1..s.len() {
            if s[i] == s[j] {
                matches += 1;
            }
        }
    }
    return format!("Found {} matches", matches);
}

async fn cpu_intensive_task() -> String {
    let start = std::time::Instant::now();
    let result = process_cpu().await;
    // tracing::debug!("Found {} matches", matches);
    // tracing::debug!("Elapsed time: {:?}", start.elapsed());
    return format!("Elapsed time: {:?} found: {}", start.elapsed(), result);
}
// basic handler that responds with a static string
async fn root() -> &'static str {
    "Hello, World!"
}

async fn create_user(
    // this argument tells axum to parse the request body
    // as JSON into a `CreateUser` type
    Json(payload): Json<CreateUser>,
) -> (StatusCode, Json<User>) {
    // insert your application logic here
    let user = User {
        id: 1337,
        username: payload.username,
    };

    // this will be converted into a JSON response
    // with a status code of `201 Created`
    (StatusCode::CREATED, Json(user))
}

// the input to our `create_user` handler
#[derive(Deserialize)]
struct CreateUser {
    username: String,
}

// the output to our `create_user` handler
#[derive(Serialize)]
struct User {
    id: u64,
    username: String,
}