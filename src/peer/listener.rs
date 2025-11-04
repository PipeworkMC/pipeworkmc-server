use crate::{
    prelude::*,
    peer::{
        Peer,
        reader::{
            PeerReader,
            INCOMING_PACKET_BOUND,
            read_peer_incoming_packets,
            handle_reader_incoming_events
        },
        writer::{
            PeerWriter,
            write_peer_outgoing_packets,
            on_packet_send
        }
    }
};
use core::net::{
    SocketAddr,
    SocketAddrV4,
    Ipv4Addr
};
use core::mem;
use std::borrow::Cow;
use bevy::{
    prelude::*,
    ecs::entity_disabling::Internal,
    tasks::{
        TaskPool,
        Task
    }
};
use smol::{
    channel,
    net::TcpListener
};


#[derive(Clone, Resource)]
pub struct PeerListenerPlugin<'l> {
    pub bind_addrs : Cow<'l, [SocketAddr]>
}
impl Default for PeerListenerPlugin<'_> {
    fn default() -> Self { const { Self {
        bind_addrs : Cow::Borrowed(&[ SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(0, 0, 0, 0), 25565)) ])
    } } }
}
impl Plugin for PeerListenerPlugin<'static> {
    fn build(&self, app : &mut App) {
        app
            .insert_resource(self.clone())
            .add_systems(Startup, init_listener)
            .add_systems(Update, add_accepted_peers)
            .add_systems(Update, handle_reader_incoming_events)
        ;
    }
}

type NewPeer = (Peer, PeerReader, PeerWriter, Internal,);

#[derive(Component)]
struct PeerListener {
    #[expect(dead_code)]
    task      : Task<()>,
    new_peers : channel::Receiver<NewPeer>
}

fn init_listener(
    mut cmds    : Commands,
    mut r_addrs : ResMut<PeerListenerPlugin<'static>>
) {
    let (new_peers_sender, new_peers_receiver,) = channel::unbounded();
    cmds.spawn((
        PeerListener {
            task      : IoTaskPool::get_or_init(TaskPool::new).spawn(
                accept_peers(
                    mem::take(&mut r_addrs.bind_addrs),
                    new_peers_sender
                )
            ),
            new_peers : new_peers_receiver
        },
        Internal
    ));
    cmds.remove_resource::<PeerListenerPlugin>();
}

async fn accept_peers(
    bind_addrs       : Cow<'static, [SocketAddr]>,
    new_peers_sender : channel::Sender<NewPeer>
) {
    let listener = TcpListener::bind(&*bind_addrs).await.unwrap();
    loop {
        let (stream, remote_addr,) = listener.accept().await.unwrap();
        let (incoming_reader_events_sender, incoming_reader_events_receiver,) = channel::bounded(INCOMING_PACKET_BOUND);
        let (outgoing_writer_events_sender, outgoing_writer_events_receiver,) = channel::unbounded();
        let task_pool = IoTaskPool::get();
        new_peers_sender.send((
            Peer {
                remote_addr
            },
            PeerReader {
                task            : task_pool.spawn(read_peer_incoming_packets(stream.clone(), incoming_reader_events_sender)),
                incoming_events : incoming_reader_events_receiver
            },
            PeerWriter {
                task            : task_pool.spawn(write_peer_outgoing_packets(stream, outgoing_writer_events_receiver)),
                outgoing_events : outgoing_writer_events_sender
            },
            Internal
        )).await.unwrap();
    }
}

fn add_accepted_peers(
    mut cmds       : Commands,
        q_listener : Single<(&mut PeerListener,), (Allow<Internal>,)>
) {
    if let Ok(new_peer) = q_listener.0.new_peers.try_recv() {
        cmds.spawn(new_peer)
            .observe(on_packet_send);
    }
}
