use axum::extract::ws::{Message as WsMessage, WebSocket};
use futures_util::{SinkExt, StreamExt};
use serde_json;
use std::sync::Arc;
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::{
    message::{ClientMessage, Message},
    room::RoomManager,
    user::User,
};

pub async fn handle_socket(socket: WebSocket, room_manager: Arc<RoomManager>) {
    let (mut sender, mut receiver) = socket.split();
    let mut user_id: Option<Uuid> = None;
    let mut current_room: Option<Uuid> = None;

    while let Some(msg) = receiver.next().await {
        match msg {
            Ok(WsMessage::Text(text)) => {
                match serde_json::from_str::<ClientMessage>(&text) {
                    Ok(client_msg) => {
                        match handle_client_message(
                            client_msg,
                            &room_manager,
                            &mut user_id,
                            &mut current_room,
                        )
                        .await
                        {
                            Ok(response) => {
                                if let Some(msg) = response {
                                    if let Ok(json) = serde_json::to_string(&msg) {
                                        let _ = sender.send(WsMessage::Text(json)).await;
                                    }
                                }
                            }
                            Err(error_msg) => {
                                let error = Message::Error {
                                    message: error_msg,
                                };
                                if let Ok(json) = serde_json::to_string(&error) {
                                    let _ = sender.send(WsMessage::Text(json)).await;
                                }
                            }
                        }
                    }
                    Err(e) => {
                        warn!("Failed to parse client message: {}", e);
                    }
                }
            }
            Ok(WsMessage::Close(_)) => {
                info!("WebSocket connection closed");
                break;
            }
            Err(e) => {
                error!("WebSocket error: {}", e);
                break;
            }
            _ => {}
        }
    }

    // Cleanup on disconnect
    if let (Some(uid), Some(room_id)) = (user_id, current_room) {
        if let Some(room) = room_manager.get_room(&room_id) {
            if let Some(user) = room.users.get(&uid) {
                let leave_msg = Message::UserLeft {
                    user_id: uid,
                    username: user.username.clone(),
                    room_id,
                };
                room_manager.broadcast_to_room(&room_id, leave_msg);
            }
        }
        room_manager.remove_user_from_room(&room_id, &uid);
    }
}

async fn handle_client_message(
    message: ClientMessage,
    room_manager: &RoomManager,
    user_id: &mut Option<Uuid>,
    current_room: &mut Option<Uuid>,
) -> Result<Option<Message>, String> {
    match message {
        ClientMessage::CreateRoom {
            room_name,
            username,
            encrypted,
        } => {
            let user = User::new(username);
            let uid = user.id;
            let room_id = room_manager.create_room(room_name.clone(), user, encrypted);
            
            *user_id = Some(uid);
            *current_room = Some(room_id);

            Ok(Some(Message::RoomCreated {
                room_id,
                room_name,
                encrypted,
            }))
        }
        ClientMessage::JoinRoom { room_id, username } => {
            let user = User::new(username.clone());
            let uid = user.id;

            room_manager.add_user_to_room(&room_id, user)?;
            *user_id = Some(uid);
            *current_room = Some(room_id);

            let join_msg = Message::UserJoined {
                user_id: uid,
                username,
                room_id,
            };
            room_manager.broadcast_to_room(&room_id, join_msg.clone());

            Ok(Some(join_msg))
        }
        ClientMessage::SendMessage {
            room_id,
            content,
            encrypted,
        } => {
            if let Some(uid) = user_id {
                if let Some(room) = room_manager.get_room(&room_id) {
                    if let Some(user) = room.users.get(uid) {
                        let msg = Message::TextMessage {
                            id: Uuid::new_v4(),
                            user_id: *uid,
                            username: user.username.clone(),
                            room_id,
                            content,
                            encrypted,
                            timestamp: chrono::Utc::now().timestamp(),
                        };
                        room_manager.broadcast_to_room(&room_id, msg);
                    }
                }
            }
            Ok(None)
        }
        ClientMessage::ShareFile {
            room_id,
            filename,
            file_type,
            file_size,
            encrypted,
        } => {
            if let Some(uid) = user_id {
                if let Some(room) = room_manager.get_room(&room_id) {
                    if let Some(user) = room.users.get(uid) {
                        let msg = Message::FileShare {
                            id: Uuid::new_v4(),
                            user_id: *uid,
                            username: user.username.clone(),
                            room_id,
                            filename,
                            file_type,
                            file_size,
                            encrypted,
                            timestamp: chrono::Utc::now().timestamp(),
                        };
                        room_manager.broadcast_to_room(&room_id, msg);
                    }
                }
            }
            Ok(None)
        }
        ClientMessage::WebRTCSignal {
            room_id,
            to_user,
            signal,
        } => {
            if let Some(from_user) = user_id {
                let signal_msg = Message::WebRTCSignal {
                    from_user: *from_user,
                    to_user,
                    room_id,
                    signal,
                };
                room_manager.broadcast_to_room(&room_id, signal_msg);
            }
            Ok(None)
        }
    }
}