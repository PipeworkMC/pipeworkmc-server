use crate::{
    prelude::*,
    peer::PeerDisconnect
};
use pipeworkmc_data::{
    Minecraft,
    varint::VarInt,
    netzer::NetEncode
};
use pipeworkmc_packet::meta::PacketState;
use bevy::{
    prelude::*,
    tasks::Task
};
use smol::{
    channel, io::AsyncWriteExt, net::TcpStream
};


mod outgoing;
pub(super) use outgoing::*;


#[derive(Component)]
pub(super) struct PeerWriter {
    #[expect(dead_code)]
    pub(super) task            : Task<()>,
    pub(super) outgoing_events : channel::Sender<PeerWriterOutgoingEvent>
}

struct PeerWriterState {
    stream          : TcpStream,
    state           : PacketState,
    write_buf       : Vec<u8>,
    outgoing_events : channel::Receiver<PeerWriterOutgoingEvent>
}

impl PeerWriterState {

    async fn write<T : NetEncode<Minecraft>>(&mut self, value : &T) -> Result<(), PeerDisconnect> {
        // TODO: compress and encrypt.
        self.write_buf.clear();
        T::encode(value, &mut self.write_buf).await.map_err(PeerDisconnect::from)?;
        <VarInt<u32> as NetEncode<Minecraft>>::encode(&VarInt::<u32>(self.write_buf.len() as u32), &mut self.stream).await.map_err(PeerDisconnect::from)?;
        self.stream.write_all(&self.write_buf).await?;
        Ok(())
    }

}

pub(super) async fn write_peer_outgoing_packets(
    stream          : TcpStream,
    outgoing_events : channel::Receiver<PeerWriterOutgoingEvent>
) {
    let mut peer = PeerWriterState {
        stream,
        state           : PacketState::Handshake,
        write_buf       : Vec::new(),
        outgoing_events
    };
    let disconnect : Result<(), PeerDisconnect> = (async {
        loop {
            if let Ok(event) = peer.outgoing_events.recv().await { match (event) {

                PeerWriterOutgoingEvent::Packet(packet) => { peer.write(&packet).await?; }

            } }
        }
    }).await;

    let disconnect = disconnect.err().unwrap_or(PeerDisconnect::Disconnected);
    todo!("send on incoming channel: {disconnect:?}");
}
