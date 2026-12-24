//! THE ROUTES AN APPLICATION WRITES around the captcha, as `docs/routes.md` gives them for axum: they answer what the
//! handlers of blackcube/lockbot answer — the challenge as JSON, the verdict `{"captcha": bool}` —, which is what
//! `@blackcube/lockbot` reads in the browser.

use std::convert::Infallible;

use axum::body::Body;
use axum::extract::State;
use axum::http::{Request, StatusCode, header};
use axum::routing::{get, post};
use axum::{Form, Json, Router};
use blackcube_lockbot::{Algorithm, Captcha, Challenge, Lockbot, LockbotOptions, Solution, compute_hash};
use http_body_util::BodyExt;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tower::ServiceExt;

const SALT: &str = "49811cb7eff32eb42d9ad37b1de98c21a73b764d4192a32eeddd36b0cdb60074";
const HASH: &str = "bb662d378699a4e535c9622a4bab5b098871d1e2c12dff442286ca9d002155b9";

#[derive(Serialize)]
struct Verdict {
    captcha: bool,
}

#[derive(Deserialize)]
struct Contact {
    captcha: String,
}

async fn challenge(State(captcha): State<Lockbot>) -> Result<Json<Challenge>, Infallible> {
    Ok(Json(captcha.generate_challenge().await?))
}

async fn solution(State(captcha): State<Lockbot>, Json(solution): Json<Solution>) -> Result<Json<Verdict>, Infallible> {
    let is_verified = captcha
        .verify_solution(
            &solution.salt,
            &solution.hash,
            solution.solution,
            Some(solution.algorithm),
        )
        .await?;

    Ok(Json(Verdict { captcha: is_verified }))
}

async fn contact(State(captcha): State<Lockbot>, Form(contact): Form<Contact>) -> Result<StatusCode, Infallible> {
    let is_human = match captcha.unserialize_solution(&contact.captcha) {
        Some(solution) => {
            captcha
                .verify_solution(
                    &solution.salt,
                    &solution.hash,
                    solution.solution,
                    Some(solution.algorithm),
                )
                .await?
        }
        None => false,
    };

    match is_human {
        true => Ok(StatusCode::NO_CONTENT),
        false => Ok(StatusCode::BAD_REQUEST),
    }
}

fn application() -> Router {
    let options = LockbotOptions::new(0, 50, Algorithm::Sha512).expect("a range");

    Router::new()
        .route("/lockbot/challenge", get(challenge))
        .route("/lockbot/solution", post(solution))
        .route("/contact", post(contact))
        .with_state(Lockbot::new(options))
}

async fn answer(request: Request<Body>) -> (StatusCode, Vec<u8>) {
    let response = application().oneshot(request).await.expect("an answer");
    let status = response.status();
    let body = response.into_body().collect().await.expect("a body").to_bytes();

    (status, body.to_vec())
}

async fn post_solution(body: Value) -> (StatusCode, Vec<u8>) {
    let request = Request::post("/lockbot/solution")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .expect("a request");

    answer(request).await
}

async fn post_contact(line: &str) -> StatusCode {
    let request = Request::post("/contact")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(format!("captcha={}", line.replace(':', "%3A"))))
        .expect("a request");

    answer(request).await.0
}

#[tokio::test]
async fn answers_the_challenge_as_the_browser_reads_it() {
    let request = Request::get("/lockbot/challenge")
        .body(Body::empty())
        .expect("a request");
    let (status, body) = answer(request).await;
    let challenge: Value = serde_json::from_slice(&body).expect("a challenge");
    let keys: Vec<&String> = challenge.as_object().expect("an object").keys().collect();

    assert_eq!(status, StatusCode::OK);
    assert_eq!(keys, ["algorithm", "hash", "salt"]);
    assert_eq!(challenge["algorithm"], "sha512");
    assert_eq!(challenge["salt"].as_str().expect("a salt").len(), 64);
    assert_eq!(challenge["hash"].as_str().expect("a hash").len(), 128);
}

#[tokio::test]
async fn answers_the_verdict_of_a_solution_with_the_algorithm_it_names() {
    let reference = json!({ "algorithm": "sha256", "salt": SALT, "hash": HASH, "solution": 19 });
    let wrong_number = json!({ "algorithm": "sha256", "salt": SALT, "hash": HASH, "solution": 20 });
    let upper_case = json!({ "algorithm": "SHA256", "salt": SALT, "hash": HASH, "solution": 19 });

    assert_eq!(
        post_solution(reference).await,
        (StatusCode::OK, br#"{"captcha":true}"#.to_vec())
    );
    assert_eq!(
        post_solution(wrong_number).await,
        (StatusCode::OK, br#"{"captcha":false}"#.to_vec())
    );
    assert_eq!(
        post_solution(upper_case).await,
        (StatusCode::OK, br#"{"captcha":true}"#.to_vec())
    );
}

#[tokio::test]
async fn refuses_a_body_that_is_not_a_solution_before_the_captcha() {
    let refused_bodies = [
        json!({ "algorithm": "SHA-256", "salt": SALT, "hash": HASH, "solution": 19 }),
        json!({ "algorithm": "sha256", "salt": SALT, "hash": HASH, "solution": "19" }),
        json!({ "algorithm": "sha256", "salt": SALT, "hash": HASH, "solution": -19 }),
        json!({ "salt": SALT, "hash": HASH, "solution": 19 }),
    ];

    for refused_body in refused_bodies {
        let (status, _) = post_solution(refused_body.clone()).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{refused_body}");
    }
}

#[tokio::test]
async fn reads_the_line_of_a_form() {
    let generated_salt = "a".repeat(64);
    let generated_hash = compute_hash(Algorithm::Sha512, &generated_salt, 42);

    assert_eq!(
        post_contact(&format!("{SALT}:{HASH}:19:sha256")).await,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        post_contact(&format!("{generated_salt}:{generated_hash}:42:sha512")).await,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        post_contact(&format!("{SALT}:{HASH}:20:sha256")).await,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        post_contact(&format!("{SALT}:{HASH}:19")).await,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(post_contact("").await, StatusCode::BAD_REQUEST);
}
