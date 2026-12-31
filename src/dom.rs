use wasm_bindgen::prelude::*;
use web_sys::{Event, HtmlElement};

pub fn window() -> web_sys::Window {
    web_sys::window().unwrap_throw()
}

pub fn el(id: &str) -> HtmlElement {
    window()
        .document()
        .unwrap_throw()
        .get_element_by_id(id)
        .unwrap_or_else(|| wasm_bindgen::throw_str(&format!("Thiếu phần tử #{id}")))
        .unchecked_into()
}

pub fn value(id: &str) -> String {
    field_value(&el(id))
}

pub fn field_value(field: &web_sys::Element) -> String {
    if let Some(input) = field.dyn_ref::<web_sys::HtmlInputElement>() {
        input.value()
    } else if let Some(select) = field.dyn_ref::<web_sys::HtmlSelectElement>() {
        select.value()
    } else {
        field
            .unchecked_ref::<web_sys::HtmlTextAreaElement>()
            .value()
    }
}

pub fn num(id: &str) -> f64 {
    value(id)
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .unwrap_or_default()
}

pub fn text(id: &str, content: impl AsRef<str>) {
    el(id).set_text_content(Some(content.as_ref()));
}

/// One listener per control, kept for the page's lifetime. Dynamic rows use delegation.
pub fn on(id: &str, event: &str, handler: impl FnMut(Event) + 'static) {
    let callback = Closure::<dyn FnMut(Event)>::new(handler);
    el(id)
        .add_event_listener_with_callback(event, callback.as_ref().unchecked_ref())
        .unwrap_throw();
    callback.forget();
}
