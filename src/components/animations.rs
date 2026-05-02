/// Initialize scroll-triggered animations via IntersectionObserver.
/// Observes all elements with `data-animate` attributes and adds a `.visible`
/// CSS class when they enter the viewport, triggering CSS transitions.
#[cfg(feature = "hydrate")]
pub fn init_scroll_animations() {
    use wasm_bindgen::prelude::*;
    use wasm_bindgen::JsCast;
    use web_sys::{Element, IntersectionObserver, IntersectionObserverInit};

    let window = web_sys::window().unwrap();
    let document = window.document().unwrap();

    let callback = Closure::wrap(Box::new(move |entries: Vec<web_sys::IntersectionObserverEntry>| {
        for entry in entries {
            if entry.is_intersecting() {
                let target = entry.target();
                if let Some(el) = target.dyn_ref::<Element>() {
                    let _ = el.class_list().add_1("visible");
                }
            }
        }
    }) as Box<dyn FnMut(Vec<web_sys::IntersectionObserverEntry>)>);

    let opts = IntersectionObserverInit::new();
    opts.set_threshold(&JsValue::from_f64(0.1));
    opts.set_root_margin("0px 0px -50px 0px");

    let observer = IntersectionObserver::new_with_options(
        callback.as_ref().unchecked_ref(),
        &opts,
    )
    .unwrap();

    // Mark elements as ready (CSS hides them) then observe.
    // Elements already in viewport get .visible immediately.
    if let Ok(elements) = document.query_selector_all("[data-animate]") {
        for i in 0..elements.length() {
            if let Some(el) = elements.get(i) {
                let element: &web_sys::Element = el.unchecked_ref();
                // Mark ready — CSS only hides after this attribute exists
                let _ = element.set_attribute("data-animate-ready", "");
                observer.observe(element);
            }
        }
    }

    // Keep callback alive for the lifetime of the page
    callback.forget();
}

/// Hide/show navbar on scroll direction.
/// Hides nav when scrolling down past 200px, shows when scrolling up.
#[cfg(feature = "hydrate")]
pub fn init_navbar_scroll() {
    use std::cell::Cell;
    use wasm_bindgen::prelude::*;

    let window = web_sys::window().unwrap();
    let document = window.document().unwrap();

    // Track last scroll position to detect direction
    let last_y: Cell<f64> = Cell::new(0.0);

    let callback = Closure::wrap(Box::new(move || {
        let scroll_y = web_sys::window().unwrap().scroll_y().unwrap_or(0.0);
        let last = last_y.get();

        if let Some(nav) = document.query_selector("nav").unwrap() {
            if scroll_y > 200.0 && scroll_y > last {
                // Scrolling down past threshold: hide
                nav.set_attribute(
                    "style",
                    "transform: translateY(-100%); transition: transform 0.3s ease",
                )
                .ok();
            } else {
                // Scrolling up or near top: show
                nav.set_attribute(
                    "style",
                    "transform: translateY(0); transition: transform 0.3s ease",
                )
                .ok();
            }
        }

        last_y.set(scroll_y);
    }) as Box<dyn FnMut()>);

    window
        .add_event_listener_with_callback("scroll", callback.as_ref().unchecked_ref())
        .ok();
    callback.forget();
}

/// Initialize scroll progress bar at the top of the page.
#[cfg(feature = "hydrate")]
pub fn init_scroll_progress() {
    use wasm_bindgen::prelude::*;

    let callback = Closure::wrap(Box::new(move || {
        let window = web_sys::window().unwrap();
        let document = window.document().unwrap();
        let scroll_y = window.scroll_y().unwrap_or(0.0);
        let body = document.body().unwrap();
        let doc_height = body.scroll_height() as f64;
        let win_height = window.inner_height().unwrap().as_f64().unwrap();
        let progress = (scroll_y / (doc_height - win_height)) * 100.0;

        if let Some(el) = document.get_element_by_id("scroll-progress") {
            el.set_attribute("style", &format!(
                "width: {:.1}%; background: linear-gradient(90deg, #66C0F4, #00F0FF, #B800FF); height: 3px; position: fixed; top: 0; left: 0; z-index: 9999; transition: width 0.15s;",
                progress.min(100.0)
            )).ok();
        }
    }) as Box<dyn FnMut()>);

    web_sys::window().unwrap()
        .add_event_listener_with_callback("scroll", callback.as_ref().unchecked_ref())
        .ok();
    callback.forget();
}

/// No-op stubs for SSR builds where web-sys is not available.
#[cfg(not(feature = "hydrate"))]
pub fn init_scroll_animations() {}

#[cfg(not(feature = "hydrate"))]
pub fn init_navbar_scroll() {}

#[cfg(not(feature = "hydrate"))]
pub fn init_scroll_progress() {}
