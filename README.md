# Rust Wasm Vue!

This is a simple example of using Rust and WebAssembly with Vue.js.

[Live Demo](https://github.com/fiakkasa/rust-wasm-vue/src)

## Installation

- Ensure the latest NodeJS 24 LTS is available and Rust is [installed](https://rust-lang.org/tools/install/).
- Ensure `wasm-pack` is installed or install by running: `cargo install wasm-pack`
- Build Rust by running: `npm run compile` or `wasm-pack build --target web --out-dir src/pkg`

## Running the project

- cli: `npm run start`.

📝 The project uses `lite-server` to serve the assets and is configured using `bs-config.json`.

## References

- https://vuejs.org
- https://doc.rust-lang.org/stable/book/
- https://wasm-bindgen.github.io/wasm-bindgen/
- https://rust-lang.org/tools/install/
