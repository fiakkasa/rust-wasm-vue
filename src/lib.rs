use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    // Use `js_namespace` here to bind `console.log(..)` instead of just
    // `log(..)`
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);

    // The `console.log` is quite polymorphic, so we can bind it with multiple
    // signatures. Note that we need to use `js_name` to ensure we always call
    // `log` in JS.
    #[wasm_bindgen(js_namespace = console, js_name = log)]
    fn log_u32(a: u32);

    // Multiple arguments too!
    #[wasm_bindgen(js_namespace = console, js_name = log)]
    fn log_many(a: &str, b: &str);
}

static QUOTES: [&str; 10] = [
    "Stay curious.",
    "Build boldly.",
    "Small steps compound.",
    "Clarity beats complexity.",
    "Momentum matters.",
    "Think in systems.",
    "Ship, learn, iterate.",
    "Constraints spark creativity.",
    "Focus fuels progress.",
    "Consistency wins."
];

#[wasm_bindgen]
pub fn random_quote() -> String {
    let now = js_sys::Date::now() as u64;
    let index = (now % QUOTES.len() as u64) as usize;
    let result = QUOTES[index].to_string();
    let formatted_index = format!("Quote of index {}: {}", index, result);
    
    log(&formatted_index);

    result
}
