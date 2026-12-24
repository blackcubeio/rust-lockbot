# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

## [1.0.0] - 2026-12-24

The port of `blackcube/lockbot` 1.0.0.

- `Captcha`: `generate_challenge`, `verify_solution`, `unserialize_solution`, and the three extension points
  `secure_salt`, `anti_replay`, `pre_check_validity`. A trait whose methods all have a body: a type is a captcha as soon
  as it gives its options and its error. A wrong solution is `Ok(false)`; an error is a captcha that could not check.
- `Lockbot`: the captcha as it is; its error is `Infallible`.
- `LockbotOptions`: the range of the secret number and the algorithm, checked when they are built.
- `Algorithm`: `sha1`, `sha256`, `sha384`, `sha512`, read without their case.
- `Challenge` and `Solution`: what the browser receives and what it answers, as JSON.
- `compute_hash`, `is_same_hash`, `random_salt`, `random_secret_number`: what a captcha that redefines the generation
  or the verification is written with.
- Documentation: `docs/` for developers, `llm-doc/` for LLMs, shipped in the crate; the examples of `docs/` are
  compiled by the tests.
