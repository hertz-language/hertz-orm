# Contributing

Review the [Hertz compiler architecture](https://github.com/hertz-language/hertz/tree/main/docs). Keep relational and document semantics explicit. Add boundary tests and update architecture docs for changes. Do not claim unsupported backend behavior.

Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo test --workspace --all-features`.
