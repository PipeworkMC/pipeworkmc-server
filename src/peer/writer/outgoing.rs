use crate::{
    prelude::*,
    peer::{
        PacketSend,
        writer::PeerWriter
    }
};
use pipeworkmc_packet::s2c::S2CPackets;
use core::mem;
use bevy::{
    prelude::*,
    ecs::entity_disabling::Internal
};



pub(in crate::peer) enum PeerWriterOutgoingEvent {
    Packet(S2CPackets<'static>)
}

pub(in crate::peer) fn on_packet_send(
    mut send      : On<PacketSend>,
        q_readers : Query<(&PeerWriter,), (Allow<Internal>,)>
) {
    if let Some(packet) = mem::take(&mut send.packet)
        && let Ok((writer,)) = q_readers.get(send.peer)
    {
        _ = writer.outgoing_events.send_blocking(PeerWriterOutgoingEvent::Packet(packet));
    }
}
