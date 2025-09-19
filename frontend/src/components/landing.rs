use yew::prelude::*;
use yew_router::prelude::*;
use web_sys::HtmlInputElement;

use crate::{services::websocket::WebSocketService, types::{AppRoute, ClientMessage}};

#[function_component(Landing)]
pub fn landing() -> Html {
    let navigator = use_navigator().unwrap();
    let room_name = use_state(|| String::new());
    let username = use_state(|| String::new());
    let encrypted = use_state(|| false);
    let is_creating = use_state(|| false);

    let on_room_name_change = {
        let room_name = room_name.clone();
        Callback::from(move |e: Event| {
            let input: HtmlInputElement = e.target_unchecked_into();
            room_name.set(input.value());
        })
    };

    let on_username_change = {
        let username = username.clone();
        Callback::from(move |e: Event| {
            let input: HtmlInputElement = e.target_unchecked_into();
            username.set(input.value());
        })
    };

    let on_encrypted_change = {
        let encrypted = encrypted.clone();
        Callback::from(move |e: Event| {
            let input: HtmlInputElement = e.target_unchecked_into();
            encrypted.set(input.checked());
        })
    };

    let on_create_room = {
        let room_name = room_name.clone();
        let username = username.clone();
        let encrypted = encrypted.clone();
        let is_creating = is_creating.clone();
        let navigator = navigator.clone();
        
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            
            if room_name.trim().is_empty() || username.trim().is_empty() {
                return;
            }
            
            is_creating.set(true);
            
            let message = ClientMessage::CreateRoom {
                room_name: (*room_name).clone(),
                username: (*username).clone(),
                encrypted: *encrypted,
            };
            
            // In a real implementation, you'd connect to WebSocket here
            // For now, simulate room creation and navigate
            let room_id = uuid::Uuid::new_v4().to_string();
            navigator.push(&AppRoute::Room { id: room_id });
        })
    };

    html! {
        <div class="landing">
            <div class="container">
                <h1>{"Private Chat Rooms"}</h1>
                <p>
                    {"Create secure, private chat rooms with up to 5 friends. "}
                    {"Share files directly with peer-to-peer connections and optional end-to-end encryption."}
                </p>
                
                <form class="create-room-form" onsubmit={on_create_room}>
                    <div class="form-group">
                        <label for="room-name">{"Room Name"}</label>
                        <input 
                            id="room-name"
                            type="text" 
                            placeholder="Enter room name"
                            value={(*room_name).clone()}
                            onchange={on_room_name_change}
                            required=true
                        />
                    </div>
                    
                    <div class="form-group">
                        <label for="username">{"Your Name"}</label>
                        <input 
                            id="username"
                            type="text" 
                            placeholder="Enter your name"
                            value={(*username).clone()}
                            onchange={on_username_change}
                            required=true
                        />
                    </div>
                    
                    <div class="checkbox-group">
                        <input 
                            id="encrypted"
                            type="checkbox" 
                            checked={*encrypted}
                            onchange={on_encrypted_change}
                        />
                        <label for="encrypted">{"Enable end-to-end encryption"}</label>
                    </div>
                    
                    <button 
                        type="submit" 
                        class="btn"
                        disabled={*is_creating}
                    >
                        {if *is_creating { "Creating Room..." } else { "Create Room Now" }}
                    </button>
                </form>
                
                <div class="file-warning">
                    <strong>{"⚠️ File Sharing Notice:"}</strong>
                    {" Files are shared directly between users via peer-to-peer connections. "}
                    {"Files will only be available while the sharing user is online and connected to the room."}
                </div>
            </div>
        </div>
    }
}