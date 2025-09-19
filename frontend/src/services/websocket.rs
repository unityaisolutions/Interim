use gloo::console;
use wasm_bindgen::{closure::Closure, JsCast};
use web_sys::{ErrorEvent, MessageEvent, WebSocket};
use yew::Callback;

use crate::types::{ClientMessage, Message};

pub struct WebSocketService {
    ws: Option<WebSocket>,
}

impl WebSocketService {
    pub fn new() -> Self {
        Self { ws: None }
    }

    pub fn connect<F>(&mut self, on_message: F) -> Result<(), String>
    where
        F: Fn(Message) + 'static,
    {
        let ws_url = format!("ws://{}:{}/ws", 
            web_sys::window().unwrap().location().hostname().unwrap(),
            "8080"
        );
        
        let ws = WebSocket::new(&ws_url).map_err(|e| format!("Failed to create WebSocket: {:?}", e))?;
        
        let onmessage_callback = Closure::wrap(Box::new(move |e: MessageEvent| {
            if let Ok(txt) = e.data().dyn_into::<js_sys::JsString>() {
                let message_str: String = txt.into();
                if let Ok(message) = serde_json::from_str::<Message>(&message_str) {
                    on_message(message);
                } else {
                    console::error!("Failed to parse message:", &message_str);
                }
            }
        }) as Box<dyn FnMut(_)>);
        
        ws.set_onmessage(Some(onmessage_callback.as_ref().unchecked_ref()));
        onmessage_callback.forget();
        
        let onerror_callback = Closure::wrap(Box::new(move |e: ErrorEvent| {
            console::error!("WebSocket error:", &e);
        }) as Box<dyn FnMut(_)>);
        
        ws.set_onerror(Some(onerror_callback.as_ref().unchecked_ref()));
        onerror_callback.forget();
        
        self.ws = Some(ws);
        Ok(())
    }

    pub fn send_message(&self, message: &ClientMessage) -> Result<(), String> {
        if let Some(ws) = &self.ws {
            let json = serde_json::to_string(message)
                .map_err(|e| format!("Failed to serialize message: {}", e))?;
            ws.send_with_str(&json)
                .map_err(|e| format!("Failed to send message: {:?}", e))?;
        }
        Ok(())
    }
}