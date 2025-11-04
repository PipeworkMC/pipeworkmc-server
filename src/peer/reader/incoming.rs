use crate::{
    prelude::*,
    peer::{
        PeerDisconnect,
        reader::PeerReader,
        PacketRecv
    }
};
use pipeworkmc_packet::c2s::C2SPackets;
use bevy::{
    prelude::*,
    ecs::entity_disabling::Internal
};


pub(in crate::peer) enum PeerReaderIncomingEvent {
    Packet(C2SPackets<'static>),
    Disconnect(PeerDisconnect)
}

pub(in crate::peer) fn handle_reader_incoming_events(
    pcmds     : ParallelCommands,
    q_readers : Query<(Entity, &PeerReader,), (Allow<Internal>,)>
) {
    q_readers.par_iter().for_each(|(entity, reader,)| {
        while let Ok(event) = reader.incoming_events.try_recv() { match (event) {

            PeerReaderIncomingEvent::Packet(packet) => {
                pcmds.command_scope(|mut cmds| cmds.trigger(PacketRecv {
                    peer   : entity,
                    packet
                }));
            },

            PeerReaderIncomingEvent::Disconnect(_) => { // TODO: Do something with the disconnect value.
                pcmds.command_scope(|mut cmds| cmds.entity(entity).despawn());
            }

        } }
    });
}
