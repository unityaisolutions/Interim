use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::broadcast;
use uuid::Uuid;

use crate::{message::Message, user::User};

#[derive(Debug, Clone)]
pub struct Room {
    pub id: Uuid,
    pub name: String,
    pub creator: Uuid,
    pub users: HashMap<Uuid, User>,
    pub max_users: usize,
    pub encrypted: bool,
    pub tx: broadcast::Sender<Message>,
}

impl Room {
    pub fn new(name: String, creator: User, encrypted: bool) -> Self {
        let (tx, _) = broadcast::channel(1000);
        let id = Uuid::new_v4();
        let creator_id = creator.id;
        let mut users = HashMap::new();
        users.insert(creator_id, creator);

        Self {
            id,
            name,
            creator: creator_id,
            users,
            max_users: 6,
            encrypted,
            tx,
        }
    }

    pub fn add_user(&mut self, user: User) -> Result<(), String> {
        if self.users.len() >= self.max_users {
            return Err("Room is full".to_string());
        }

        if self.users.contains_key(&user.id) {
            return Err("User already in room".to_string());
        }

        self.users.insert(user.id, user);
        Ok(())
    }

    pub fn remove_user(&mut self, user_id: Uuid) -> bool {
        self.users.remove(&user_id).is_some()
    }

    pub fn broadcast(&self, message: Message) {
        let _ = self.tx.send(message);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Message> {
        self.tx.subscribe()
    }
}

pub struct RoomManager {
    rooms: DashMap<Uuid, Room>,
}

impl RoomManager {
    pub fn new() -> Self {
        Self {
            rooms: DashMap::new(),
        }
    }

    pub fn create_room(&self, name: String, creator: User, encrypted: bool) -> Uuid {
        let room = Room::new(name, creator, encrypted);
        let room_id = room.id;
        self.rooms.insert(room_id, room);
        room_id
    }

    pub fn get_room(&self, room_id: &Uuid) -> Option<Room> {
        self.rooms.get(room_id).map(|r| r.clone())
    }

    pub fn add_user_to_room(&self, room_id: &Uuid, user: User) -> Result<(), String> {
        match self.rooms.get_mut(room_id) {
            Some(mut room) => room.add_user(user),
            None => Err("Room not found".to_string()),
        }
    }

    pub fn remove_user_from_room(&self, room_id: &Uuid, user_id: &Uuid) -> bool {
        match self.rooms.get_mut(room_id) {
            Some(mut room) => {
                let removed = room.remove_user(*user_id);
                if room.users.is_empty() {
                    self.rooms.remove(room_id);
                }
                removed
            }
            None => false,
        }
    }

    pub fn broadcast_to_room(&self, room_id: &Uuid, message: Message) {
        if let Some(room) = self.rooms.get(room_id) {
            room.broadcast(message);
        }
    }

    pub fn subscribe_to_room(&self, room_id: &Uuid) -> Option<broadcast::Receiver<Message>> {
        self.rooms.get(room_id).map(|room| room.subscribe())
    }
}