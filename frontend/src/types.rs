use serde::{Deserialize, Serialize};
use uuid::Uuid;
use yew_router::prelude::*;

#[derive(Clone, Routable, PartialEq)]
pub enum AppRoute {
    #[at("/")]
    Home,
    #[at("/room/:id")]
    Room { id: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Message {
    UserJoined {
        user_id: Uuid,
        username: String,
        room_id: Uuid,
    },
    UserLeft {
        user_id: Uuid,
        username: String,
        room_id: Uuid,
    },
    TextMessage {
        id: Uuid,
        user_id: Uuid,
        username: String,
        room_id: Uuid,
        content: String,
        encrypted: bool,
        timestamp: i64,
    },
    FileShare {
        id: Uuid,
        user_id: Uuid,
        username: String,
        room_id: Uuid,
        filename: String,
        file_type: String,
        file_size: u64,
        encrypted: bool,
        timestamp: i64,
    },
    WebRTCSignal {
        from_user: Uuid,
        to_user: Uuid,
        room_id: Uuid,
        signal: serde_json::Value,
    },
    RoomCreated {
        room_id: Uuid,
        room_name: String,
        encrypted: bool,
    },
    Error {
        message: String,
    },
}

#[derive(Debug, Serialize)]
#[serde(tag = "type")]
pub enum ClientMessage {
    CreateRoom {
        room_name: String,
        username: String,
        encrypted: bool,
    },
    JoinRoom {
        room_id: Uuid,
        username: String,
    },
    SendMessage {
        room_id: Uuid,
        content: String,
        encrypted: bool,
    },
    ShareFile {
        room_id: Uuid,
        filename: String,
        file_type: String,
        file_size: u64,
        encrypted: bool,
    },
    WebRTCSignal {
        room_id: Uuid,
        to_user: Uuid,
        signal: serde_json::Value,
    },
}