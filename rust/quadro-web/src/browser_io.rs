use eframe::egui;
use serde::Deserialize;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

#[derive(Clone, Debug, Deserialize)]
pub struct FilePayload {
    pub name: String,
    pub text: String,
}

#[derive(Clone, Debug)]
pub enum BrowserEvent {
    Import(FilePayload),
    Linked(FilePayload),
    LinkedSaved(String),
    LinkedWrite(bool),
    Error(String),
}

#[wasm_bindgen(inline_js = r#"
let linkedHandle = null;
let linkedWriteQueue = Promise.resolve();
const pendingActions = [];
const pendingCommands = [];
let lastA11ySnapshot = '';
globalThis.__QUADRO_PUSH_ACTION__ = text => pendingActions.push(text);

function readFile(file) {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result ?? ''));
    reader.onerror = () => reject(reader.error ?? new Error('file read failed'));
    reader.readAsText(file);
  });
}

export async function quadroPickTextFile() {
  const input = document.createElement('input');
  input.type = 'file';
  input.accept = '.qdf,.json,application/json,text/plain,*/*';
  input.hidden = true;
  document.body.append(input);
  try {
    const file = await new Promise(resolve => {
      input.addEventListener('change', () => resolve(input.files?.[0] ?? null), { once: true });
      input.addEventListener('cancel', () => resolve(null), { once: true });
      input.click();
    });
    if (!file) return '';
    return JSON.stringify({ name: file.name, text: await readFile(file) });
  } finally {
    input.remove();
  }
}

export async function quadroOpenLinkedFile() {
  if (!('showOpenFilePicker' in window)) return '';
  try {
    const picker = window.showOpenFilePicker({
      types: [{
        description: 'QUADRO design',
        accept: { 'application/json': ['.json'] },
      }],
    });
    const [handle] = await picker;
    const file = await handle.getFile();
    linkedHandle = handle;
    return JSON.stringify({ name: file.name, text: await readFile(file) });
  } catch (error) {
    if (error?.name === 'AbortError') return '';
    throw error;
  }
}

export async function quadroLinkSaveFile(text) {
  if (!('showSaveFilePicker' in window)) return '';
  try {
    linkedHandle = await window.showSaveFilePicker({
      suggestedName: 'design.json',
      types: [{
        description: 'QUADRO design',
        accept: { 'application/json': ['.json'] },
      }],
    });
    const writable = await linkedHandle.createWritable();
    await writable.write(text);
    await writable.close();
    return linkedHandle.name;
  } catch (error) {
    if (error?.name === 'AbortError') return '';
    throw error;
  }
}

export async function quadroWriteLinkedFile(text) {
  if (!linkedHandle) return false;
  const handle = linkedHandle;
  const write = linkedWriteQueue.then(async () => {
    const writable = await handle.createWritable();
    await writable.write(text);
    await writable.close();
  });
  linkedWriteQueue = write.catch(() => {});
  try {
    await write;
    return true;
  } catch {
    return false;
  }
}

export function quadroDownloadText(text, name, mime) {
  const blob = new Blob([text], { type: mime });
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = name;
  document.body.append(link);
  link.click();
  link.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 30000);
}

export function quadroSetTestState(text) {
  window.__QUADRO_TEST_STATE__ = JSON.parse(text);
}

export function quadroPatchTestState(text) {
  const patch = JSON.parse(text);
  const current = window.__QUADRO_TEST_STATE__;
  if (!current || typeof current !== 'object') {
    window.__QUADRO_TEST_STATE__ = patch;
    return;
  }
  Object.assign(current, patch);
}

export function quadroTakePendingAction() {
  return pendingActions.shift() ?? '';
}

export function quadroTakePendingCommand() {
  return pendingCommands.shift() ?? '';
}

function activate(node) {
  if (node.action) pendingActions.push(JSON.stringify(node.action));
  if (node.command) pendingCommands.push(JSON.stringify(node.command));
  const canvas = document.querySelector('canvas');
  if (canvas) {
    canvas.dispatchEvent(new PointerEvent('pointermove', {
      bubbles: true,
      pointerId: 1,
      pointerType: 'mouse',
      clientX: 1,
      clientY: 1,
    }));
    canvas.dispatchEvent(new MouseEvent('mousemove', { bubbles: true, clientX: 1, clientY: 1 }));
  }
}

export function quadroPublishA11y(text) {
  if (text === lastA11ySnapshot) return;
  lastA11ySnapshot = text;
  const nodes = JSON.parse(text);
  let root = document.getElementById('quadro-a11y');
  if (!root) {
    root = document.createElement('div');
    root.id = 'quadro-a11y';
    root.setAttribute('role', 'application');
    root.setAttribute('aria-label', 'QUADRO 3D Designer');
    Object.assign(root.style, {
      position: 'fixed',
      left: '-10000px',
      top: '0',
      width: '1px',
      height: '1px',
      overflow: 'hidden',
    });
    document.body.append(root);
  }
  const fragment = document.createDocumentFragment();
  for (const node of nodes) {
    let element;
    if (node.role === 'heading') {
      element = document.createElement('h' + (node.level ?? 1));
      element.textContent = node.label;
    } else if (node.role === 'link') {
      element = document.createElement('a');
      element.href = node.href;
      element.target = '_blank';
      element.rel = 'noopener noreferrer';
      element.textContent = node.label;
    } else if (node.role === 'checkbox') {
      const label = document.createElement('label');
      element = document.createElement('input');
      element.type = 'checkbox';
      element.checked = !!node.checked;
      element.addEventListener('change', () => activate(node));
      label.append(element, ` ${node.label}`);
      fragment.append(label);
      continue;
    } else if (node.role === 'text') {
      element = document.createElement('span');
      element.textContent = node.label;
      fragment.append(element);
      continue;
    } else if (node.role === 'row') {
      element = document.createElement('div');
      element.setAttribute('role', 'button');
      element.tabIndex = 0;
      element.textContent = node.label;
      element.style.cursor = 'pointer';
      element.addEventListener('click', () => activate(node));
      element.addEventListener('keydown', event => {
        if (event.key === 'Enter' || event.key === ' ') {
          event.preventDefault();
          activate(node);
        }
      });
      fragment.append(element);
      continue;
    } else {
      element = document.createElement('button');
      element.type = 'button';
      element.textContent = node.label;
      element.disabled = !!node.disabled;
      element.addEventListener('click', () => activate(node));
    }
    fragment.append(element);
  }
  root.replaceChildren(fragment);
}

export function quadroIsTouchDevice() {
  return window.matchMedia('(pointer: coarse)').matches || navigator.maxTouchPoints > 0;
}

export function quadroHasFileSystemAccess() {
  return 'showSaveFilePicker' in window;
}
"#)]
extern "C" {
    #[wasm_bindgen(catch, js_name = quadroPickTextFile)]
    async fn pick_text_file() -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = quadroOpenLinkedFile)]
    async fn open_linked_file() -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = quadroLinkSaveFile)]
    async fn link_save_file(text: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = quadroWriteLinkedFile)]
    async fn write_linked_file(text: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_name = quadroDownloadText)]
    fn download_text(text: &str, name: &str, mime: &str);
    #[wasm_bindgen(js_name = quadroSetTestState)]
    fn set_test_state(text: &str);
    #[wasm_bindgen(js_name = quadroPatchTestState)]
    fn patch_test_state(text: &str);
    #[wasm_bindgen(js_name = quadroTakePendingAction)]
    fn take_pending_action() -> String;
    #[wasm_bindgen(js_name = quadroTakePendingCommand)]
    fn take_pending_command() -> String;
    #[wasm_bindgen(js_name = quadroPublishA11y)]
    fn publish_a11y(text: &str);
    #[wasm_bindgen(js_name = quadroIsTouchDevice)]
    fn is_touch_device() -> bool;
    #[wasm_bindgen(js_name = quadroHasFileSystemAccess)]
    fn has_file_system_access() -> bool;
}

#[derive(Clone)]
pub struct BrowserBridge {
    events: Rc<RefCell<Vec<BrowserEvent>>>,
    ctx: egui::Context,
}

impl BrowserBridge {
    pub fn new(ctx: egui::Context) -> Self {
        Self {
            events: Rc::new(RefCell::new(Vec::new())),
            ctx,
        }
    }

    pub fn poll(&self) -> Option<BrowserEvent> {
        self.events.borrow_mut().pop()
    }

    pub fn take_action(&self) -> Option<serde_json::Value> {
        let text = take_pending_action();
        if text.is_empty() {
            None
        } else {
            serde_json::from_str(&text).ok()
        }
    }

    pub fn take_command(&self) -> Option<serde_json::Value> {
        let text = take_pending_command();
        if text.is_empty() {
            None
        } else {
            serde_json::from_str(&text).ok()
        }
    }

    pub fn pick_file(&self) {
        let events = Rc::clone(&self.events);
        let ctx = self.ctx.clone();
        spawn_local(async move {
            let result = pick_text_file().await;
            push_payload(events, result, false);
            ctx.request_repaint();
        });
    }

    pub fn open_linked_file(&self) {
        let events = Rc::clone(&self.events);
        let ctx = self.ctx.clone();
        spawn_local(async move {
            let result = open_linked_file().await;
            push_payload(events, result, true);
            ctx.request_repaint();
        });
    }

    pub fn link_save_file(&self, text: &str) {
        let events = Rc::clone(&self.events);
        let ctx = self.ctx.clone();
        let text = text.to_owned();
        spawn_local(async move {
            match link_save_file(&text).await {
                Ok(value) => match value.as_string() {
                    Some(name) if !name.is_empty() => {
                        events.borrow_mut().push(BrowserEvent::LinkedSaved(name));
                    }
                    _ => {}
                },
                Err(error) => {
                    events
                        .borrow_mut()
                        .push(BrowserEvent::Error(format!("{error:?}")));
                }
            }
            ctx.request_repaint();
        });
    }

    pub fn write_linked_file(&self, text: &str) {
        let events = Rc::clone(&self.events);
        let ctx = self.ctx.clone();
        let text = text.to_owned();
        spawn_local(async move {
            let written = matches!(write_linked_file(&text).await, Ok(value) if value.as_bool() == Some(true));
            events.borrow_mut().push(BrowserEvent::LinkedWrite(written));
            ctx.request_repaint();
        });
    }

    pub fn download(&self, text: &str, name: &str, mime: &str) {
        download_text(text, name, mime);
    }

    pub fn publish_state(&self, text: &str) {
        set_test_state(text);
    }

    pub fn patch_state(&self, text: &str) {
        patch_test_state(text);
    }

    pub fn publish_a11y(&self, text: &str) {
        publish_a11y(text);
    }

    pub fn is_touch_device() -> bool {
        is_touch_device()
    }

    pub fn has_file_system_access() -> bool {
        has_file_system_access()
    }
}

fn push_payload(
    events: Rc<RefCell<Vec<BrowserEvent>>>,
    result: Result<JsValue, JsValue>,
    linked: bool,
) {
    match result {
        Ok(value) => {
            let Some(text) = value.as_string() else {
                return;
            };
            if text.is_empty() {
                return;
            }
            match serde_json::from_str::<FilePayload>(&text) {
                Ok(payload) => events.borrow_mut().push(if linked {
                    BrowserEvent::Linked(payload)
                } else {
                    BrowserEvent::Import(payload)
                }),
                Err(error) => events
                    .borrow_mut()
                    .push(BrowserEvent::Error(error.to_string())),
            }
        }
        Err(error) => events
            .borrow_mut()
            .push(BrowserEvent::Error(format!("{error:?}"))),
    }
}
