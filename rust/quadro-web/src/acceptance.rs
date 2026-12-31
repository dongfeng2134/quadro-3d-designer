use eframe::egui::Rect;
use serde_json::{Map, Value, json};
use std::cell::RefCell;
use std::collections::BTreeMap;

thread_local! {
    static CONTROLS: RefCell<BTreeMap<String, [f32; 4]>> =
        const { RefCell::new(BTreeMap::new()) };
}

pub fn begin_frame() {
    CONTROLS.with(|controls| controls.borrow_mut().clear());
}

pub fn record(key: &str, rect: Rect) {
    CONTROLS.with(|controls| {
        controls.borrow_mut().insert(
            key.to_owned(),
            [rect.left(), rect.top(), rect.right(), rect.bottom()],
        );
    });
}

pub fn snapshot() -> Value {
    CONTROLS.with(|controls| {
        let mut map = Map::new();
        for (key, rect) in controls.borrow().iter() {
            map.insert(
                key.clone(),
                json!({
                    "left": rect[0],
                    "top": rect[1],
                    "right": rect[2],
                    "bottom": rect[3],
                }),
            );
        }
        Value::Object(map)
    })
}
