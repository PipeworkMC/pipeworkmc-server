use crate::{
    prelude::*,
    peer::PeerDisconnect
};
use pipeworkmc_data::{
    Minecraft,
    varint::VarInt,
    netzer::NetDecode
};
use pipeworkmc_packet::{
    meta::PacketState,
    c2s::{
        C2SPackets,
        handshake::{
            C2SHandshakePackets,
            intent::Intent
        },
        status::C2SStatusPackets
    }
};
use bevy::{
    prelude::*,
    tasks::Task
};
use smol::{
    channel::{ self,
        TrySendError
    },
    net::TcpStream
};


mod incoming;
pub(super) use incoming::*;


pub(super) const INCOMING_PACKET_BOUND : usize = 32;


#[derive(Component)]
pub(super) struct PeerReader {
    #[expect(dead_code)]
    pub(super) task            : Task<()>,
    pub(super) incoming_events : channel::Receiver<PeerReaderIncomingEvent>
}

struct PeerReaderState {
    stream          : TcpStream,
    state           : PacketState,
    incoming_events : channel::Sender<PeerReaderIncomingEvent>
}

impl PeerReaderState {

    async fn incoming_packet(&self, packet : C2SPackets<'static>) -> Result<(), PeerDisconnect> {
        match (self.incoming_events.try_send(PeerReaderIncomingEvent::Packet(packet))) {
            Ok(_) => Ok(()),
            Err(TrySendError::Full(_))   => Err(PeerDisconnect::RateLimit),
            Err(TrySendError::Closed(_)) => Err(PeerDisconnect::Disconnected)
        }
    }
    async fn incoming_disconnect(&self, disconnect : PeerDisconnect) {
        _ = self.incoming_events.force_send(PeerReaderIncomingEvent::Disconnect(disconnect));
    }

    async fn read<T : NetDecode<Minecraft>>(&mut self, _packet_len : usize) -> Result<T, PeerDisconnect> {
        // TODO: Decrypt and decompress.
        T::decode(&mut self.stream).await.map_err(PeerDisconnect::from)
    }

}

pub(super) async fn read_peer_incoming_packets(
    stream          : TcpStream,
    incoming_events : channel::Sender<PeerReaderIncomingEvent>
) {
    let mut peer = PeerReaderState {
        stream,
        state           : PacketState::Handshake,
        incoming_events
    };
    let disconnect : Result<(), PeerDisconnect> = (async {
        loop {
            let packet_len = peer.read::<VarInt::<u32>>(0).await?.0 as usize;
            match (peer.state) {

                PacketState::Handshake => {
                    let C2SHandshakePackets::Intent(packet) = peer.read::<C2SHandshakePackets>(packet_len).await?;
                    // TODO: Enforce packet protocol (only for login intent).
                    // TODO: Enforced server addr option.
                    // TODO: Enforced no-transfer option.
                    peer.state = (match (packet.intent) {
                        Intent::Status       => PacketState::Status,
                        Intent::Login { .. } => PacketState::Login
                    });
                    peer.incoming_packet(C2SPackets::Handshake(C2SHandshakePackets::Intent(packet))).await?;
                },

                PacketState::Status => {
                    let packet = peer.read::<C2SStatusPackets>(packet_len).await?;
                    peer.incoming_packet(C2SPackets::Status(packet)).await?;
                },

                PacketState::Login => todo!("login"),

                PacketState::Config => todo!("config"),

                PacketState::Play => todo!("play")

            }
        }
    }).await;

    let disconnect = disconnect.err().unwrap_or(PeerDisconnect::Disconnected);
    peer.incoming_disconnect(disconnect).await;
}
