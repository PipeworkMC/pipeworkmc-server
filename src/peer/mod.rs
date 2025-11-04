use crate::prelude::*;
use pipeworkmc_packet::{
    c2s::C2SPackets,
    s2c::S2CPackets
};
use std::io::{
    Error as IoError,
    ErrorKind as IoErrorKind
};
use core::{
    error::Error as StdError,
    net::SocketAddr
};
use bevy::prelude::*;


mod listener;
pub use listener::*;

mod reader;
mod writer;

mod status;
pub use status::*;


#[derive(Component)]
pub struct Peer {
    pub(super) remote_addr : SocketAddr
}
impl Peer {
    #[inline]
    pub fn remote_addr(&self) -> SocketAddr { self.remote_addr }
}


#[derive(Debug)]
enum PeerDisconnect {
    Disconnected,
    RateLimit,
    Io(IoError),
    Other(Box<dyn StdError + Send + Sync>)
}
impl From<IoError> for PeerDisconnect {
    fn from(err : IoError) -> Self {
        if let IoErrorKind::BrokenPipe|IoErrorKind::UnexpectedEof = err.kind() {
            Self::Disconnected
        } else { PeerDisconnect::Io(err) }
    }
}
impl From<Box<dyn StdError + Send + Sync>> for PeerDisconnect {
    fn from(err : Box<dyn StdError + Send + Sync>) -> Self {
        match (err.downcast::<IoError>()) {
            Ok(err)  => Self::from(*err),
            Err(err) => Self::Other(err)
        }
    }
}


#[derive(EntityEvent)]
pub struct PacketRecv {
    #[event_target]
    pub peer   : Entity,
    pub packet : C2SPackets<'static>
}

#[derive(EntityEvent)]
pub struct PacketSend {
    #[event_target]
    pub peer   : Entity,
    pub packet : Option<S2CPackets<'static>>
}
