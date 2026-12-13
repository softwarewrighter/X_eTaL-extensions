//! three, live: the city of a seed, worked out by X_eTaL in the page
//! and drawn by the Three.js player (static/live.js calls `build`).

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

/// Builds and shows the city of a seed; what to say of it.
///
/// # Errors
///
/// The program's error.
#[wasm_bindgen]
pub fn build(seed: u32) -> Result<String, JsError> {
    three_web::build(seed, give).map_err(|e| JsError::new(&e))
}

/// Hands the city's tables to the page (`xetalThree.tables`, live.js):
/// each `{ cols, data }`, its numbers a Float64Array, kept for the calls
/// that read them.
fn give(tables: &[three_web::Table]) -> Result<(), String> {
    let list = js_sys::Array::new();
    for t in tables {
        let o = js_sys::Object::new();
        let data = js_sys::Float64Array::from(t.data.as_slice());
        let set = |k: &str, v: &JsValue| js_sys::Reflect::set(&o, &JsValue::from_str(k), v);
        set("cols", &JsValue::from_f64(t.cols as f64)).map_err(|_| "a table's cols")?;
        set("data", &data).map_err(|_| "a table's data")?;
        list.push(&o);
    }
    let three = js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("xetalThree"))
        .map_err(|_| "this page has no xetalThree")?;
    let f = js_sys::Reflect::get(&three, &JsValue::from_str("tables"))
        .ok()
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
        .ok_or("this page takes no tables (xetalThree.tables)")?;
    f.call1(&three, &list)
        .map(|_| ())
        .map_err(|_| "the page refused the tables".to_string())
}

/// The X_eTaL program that builds the city of a seed, drawn decorated
/// (HTML).
#[wasm_bindgen]
#[must_use]
pub fn rendered(seed: u32) -> String {
    three_web::rendered(seed)
}

/// What a footer says (HTML): copyright, license, repository, build.
#[wasm_bindgen]
#[must_use]
pub fn about() -> String {
    three_web::about()
}

/// A library the program imports, drawn decorated (HTML).
#[wasm_bindgen]
#[must_use]
pub fn library(name: &str) -> String {
    three_web::library(name)
}

fn main() {
    three_web::install();
}
