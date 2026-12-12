//! 001-basic-api: a small JSON REST API built with Axum.
//!
//! It keeps a list of todos in memory (they are lost when the server stops)
//! and shows the building blocks you'd use in FastAPI: routes, path
//! parameters, JSON request and response bodies, shared state and status codes.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// Models: the Rust version of Pydantic models.
//
// `Serialize` lets Axum turn the struct into JSON, and `Deserialize` lets it
// parse JSON into the struct. A request body that doesn't match the struct is
// rejected with a 4xx error before your handler runs, as in FastAPI.
// ---------------------------------------------------------------------------

#[derive(Clone, Serialize)]
struct Todo {
    id: u64,
    title: String,
    done: bool,
}

/// Body for `POST /todos`. `done` is optional and defaults to `false`.
#[derive(Deserialize)]
struct CreateTodo {
    title: String,
    #[serde(default)]
    done: bool,
}

/// Body for `PATCH /todos/{id}`. Every field is optional, so the client can
/// send only what changes. `Option<T>` is Rust's "maybe a value".
#[derive(Deserialize)]
struct UpdateTodo {
    title: Option<String>,
    done: Option<bool>,
}

// ---------------------------------------------------------------------------
// Shared state: similar to a FastAPI dependency that every request gets.
//
// `Arc` lets many requests share one value across threads. `Mutex` makes sure
// only one request changes the data at a time.
// ---------------------------------------------------------------------------

#[derive(Default)]
struct Db {
    next_id: u64,
    todos: HashMap<u64, Todo>,
}

type AppState = Arc<Mutex<Db>>;

// ---------------------------------------------------------------------------
// Handlers: one async function per endpoint.
//
// The arguments are "extractors": Axum fills them in from the request
// (`State` for shared state, `Path` for URL parts, `Json` for the body).
// ---------------------------------------------------------------------------

async fn health() -> &'static str {
    "ok"
}

async fn list_todos(State(db): State<AppState>) -> Json<Vec<Todo>> {
    let db = db.lock().unwrap();
    let mut todos: Vec<Todo> = db.todos.values().cloned().collect();
    todos.sort_by_key(|t| t.id); // HashMap has no order, so sort by id
    Json(todos)
}

async fn create_todo(
    State(db): State<AppState>,
    Json(body): Json<CreateTodo>,
) -> (StatusCode, Json<Todo>) {
    let mut db = db.lock().unwrap();
    db.next_id += 1;
    let todo = Todo {
        id: db.next_id,
        title: body.title,
        done: body.done,
    };
    db.todos.insert(todo.id, todo.clone());
    (StatusCode::CREATED, Json(todo))
}

/// Returns the todo, or 404 if no todo has this id. `Result` is Rust's way to
/// say "either a value or an error"; Axum turns each side into a response.
async fn get_todo(
    State(db): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Todo>, StatusCode> {
    let db = db.lock().unwrap();
    db.todos
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn update_todo(
    State(db): State<AppState>,
    Path(id): Path<u64>,
    Json(body): Json<UpdateTodo>,
) -> Result<Json<Todo>, StatusCode> {
    let mut db = db.lock().unwrap();
    let todo = db.todos.get_mut(&id).ok_or(StatusCode::NOT_FOUND)?;
    if let Some(title) = body.title {
        todo.title = title;
    }
    if let Some(done) = body.done {
        todo.done = done;
    }
    Ok(Json(todo.clone()))
}

async fn delete_todo(State(db): State<AppState>, Path(id): Path<u64>) -> StatusCode {
    let mut db = db.lock().unwrap();
    match db.todos.remove(&id) {
        Some(_) => StatusCode::NO_CONTENT,
        None => StatusCode::NOT_FOUND,
    }
}

// ---------------------------------------------------------------------------
// App setup: like `app = FastAPI()` plus `uvicorn.run(app)`.
// ---------------------------------------------------------------------------

#[tokio::main]
async fn main() {
    let state = AppState::default();

    let app = Router::new()
        .route("/health", get(health))
        .route("/todos", get(list_todos).post(create_todo))
        .route(
            "/todos/{id}",
            get(get_todo).patch(update_todo).delete(delete_todo),
        )
        .with_state(state);

    let addr = "127.0.0.1:3000";
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    println!("Listening on http://{addr}");
    axum::serve(listener, app).await.unwrap();
}
