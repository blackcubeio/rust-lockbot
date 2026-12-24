# Documentation — blackcube-lockbot

Lockbot is a proof of work captcha. The application picks a secret number, sends its HMAC and the key of that HMAC;
the browser tries the numbers one after the other until its own HMAC is the same, and posts the number it stopped on.
No image, no third party: the price of a form is a few seconds of computation, paid by the browser.

This crate is what a Rust application adds to issue and verify the challenges: the `Captcha`. It is the port of
`blackcube/lockbot` (Yii3): the same challenges, verified the same way. No web framework: it is called from the routes
of axum, or of any other. The browser side is `@blackcube/lockbot` (or `@blackcube/aurelia-lockbot`).

## What this crate gives you

```text
  Rust application, with this crate                             browser (@blackcube/lockbot)
  GET  route → captcha.generate_challenge() → {algorithm, salt, hash} →  getChallenge(url), solveChallenge(challenge)
  form field  ← <salt>:<hash>:<solution>:<algorithm>                  ←  stringifySolution(solution)
              → captcha.unserialize_solution(), verify_solution()
  POST route → captcha.verify_solution()    → {"captcha": bool}       ←  verifySolution(url, solution)
```

## Contents

| File | Topic |
|---|---|
| [installation.md](installation.md) | Install, the options, the captcha of the application, the tests |
| [captcha.md](captcha.md) | Generating a challenge, verifying a solution, reading the form line, the algorithm, extending the captcha, the differences with the PHP |
| [routes.md](routes.md) | The routes of the application, with axum: the challenge, the form, the verdict |

## When to use what

| You want to… | Use |
|---|---|
| Protect a form | a `GET` route answering `generate_challenge()`; in the route of the form, `unserialize_solution()` then `verify_solution()` |
| A verdict without a form | a `POST` route answering `{"captcha": verify_solution(…)?}` |
| More or less work for the browser | the highest secret number of `LockbotOptions` |
| Refuse a challenge answered twice, or not issued here | a type of the application that implements `Captcha`: `anti_replay()`, `pre_check_validity()`, `secure_salt()` |

## Conventions

- **The application routes, the crate verifies.** The crate declares no route and depends on no web framework; the
  application keeps its paths, its middlewares and its validation.
- **`false` is "not verified".** `verify_solution()` answers a boolean; `unserialize_solution()` answers `None` for a
  line that is not a solution. A wrong solution is never an error.
- **An error is "could not check".** `generate_challenge()` and `verify_solution()` answer a `Result`: the error is
  the one of the captcha of the application, when what it keeps (the challenges already answered) does not answer. It
  neither accepts nor refuses what it cannot check. `Lockbot` reads nothing: its error is `Infallible`.
- **The algorithm is named as the client sees it**: `sha1`, `sha256`, `sha384`, `sha512`, read without its case. Any
  other name is refused where it is read.
- **One captcha for the application.** It is built when the application starts and shared; nothing in it depends on
  the request, and nothing in it changes.
- **Same numbers as the PHP and the browser.** The tests replay the challenges of `blackcube/lockbot`: see
  [installation.md](installation.md).
