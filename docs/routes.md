# The routes

The crate declares no route: the application writes them, with its paths, its middlewares and its validation. Where
`blackcube/lockbot` ships two handlers, here each route is a few lines around the captcha. The examples are written
for axum; the crate does not depend on it.

```rust
use std::convert::Infallible;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Form, Json, Router};
use blackcube_lockbot::{Captcha, Challenge, Lockbot};
use serde::Deserialize;

#[derive(Deserialize)]
struct Contact {
    captcha: String,
}

async fn challenge(State(captcha): State<Lockbot>) -> Result<Json<Challenge>, Infallible> {
    Ok(Json(captcha.generate_challenge().await?))
}

async fn contact(State(captcha): State<Lockbot>, Form(contact): Form<Contact>) -> Result<StatusCode, Infallible> {
    let is_human = match captcha.unserialize_solution(&contact.captcha) {
        Some(solution) => {
            captcha
                .verify_solution(&solution.salt, &solution.hash, solution.solution, Some(solution.algorithm))
                .await?
        }
        None => false,
    };

    match is_human {
        // the form is handled here
        true => Ok(StatusCode::NO_CONTENT),
        false => Ok(StatusCode::BAD_REQUEST),
    }
}

fn routes(captcha: Lockbot) -> Router {
    Router::new()
        .route("/lockbot/challenge", get(challenge))
        .route("/contact", post(contact))
        .with_state(captcha)
}
```

`Lockbot` is copied into each request, and cannot fail: the error of the routes is `Infallible`. A captcha of the
application that holds a connection is shared instead (`State<Arc<MyCaptcha>>`), and its error becomes the answer the
application chooses when the captcha could not check:

```rust
use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use blackcube_lockbot::{Captcha, Challenge};

async fn challenge<C: Captcha + 'static>(State(captcha): State<Arc<C>>) -> Result<Json<Challenge>, StatusCode> {
    match captcha.generate_challenge().await {
        Ok(challenge) => Ok(Json(challenge)),
        // the error is logged here
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
```

| Route | Request | Answer |
|---|---|---|
| the challenge | any | `generate_challenge()`: JSON `{"algorithm": string, "salt": string, "hash": string}` |
| the form | the line `<salt>:<hash>:<solution>:<algorithm>` in a field | what the application decides; the line is read with `unserialize_solution()` |
| the verdict, when the browser asks for one | JSON `{salt, hash, solution, algorithm}` | `{"captcha": bool}` from `verify_solution()` |
| any of them, when the captcha could not check | | the error of the captcha: what the application answers, `500` most of the time |

## The challenge

Answers `generate_challenge()`. It reads nothing from the request. `@blackcube/lockbot` calls it with `getChallenge(url)`,
`@blackcube/aurelia-lockbot` with its `challengeUrl`.

## The form

The route of the form reads the line with `unserialize_solution()` and verifies it with the algorithm the line names.
A line that is not a solution answers `None`: the form is refused like a wrong solution.

## The verdict

Only when the browser asks for a verdict before sending the form (`verifySolution(url, solution)` of
`@blackcube/lockbot`). The answer of `blackcube/lockbot` is `{"captcha": bool}`, status `200`; a route that answers
the same keeps the browser side unchanged.

```rust
use std::convert::Infallible;

use axum::Json;
use axum::extract::State;
use blackcube_lockbot::{Captcha, Lockbot, Solution};
use serde::Serialize;

#[derive(Serialize)]
struct Verdict {
    captcha: bool,
}

async fn solution(
    State(captcha): State<Lockbot>,
    Json(solution): Json<Solution>,
) -> Result<Json<Verdict>, Infallible> {
    let is_verified = captcha
        .verify_solution(&solution.salt, &solution.hash, solution.solution, Some(solution.algorithm))
        .await?;

    Ok(Json(Verdict { captcha: is_verified }))
}
```

`Solution` is read from the JSON the browser sends: a string salt and hash, a number that is a positive integer, the
name of an algorithm read without its case. A body that is not one — a missing field, a number in a string, an unknown
algorithm — is refused by axum with status `422` before the route is called, where the handler of `blackcube/lockbot`
answers `{"captcha": false}`. `@blackcube/lockbot` sends what the challenge gave it, and never such a body.
