use crate::{
    prelude::*,
    peer::{
        PacketRecv,
        PacketSend
    }
};
use pipeworkmc_packet::{
    c2s::{
        C2SPackets,
        status::{
            C2SStatusPackets,
            request::C2SStatusRequestPacket,
            ping::C2SStatusPingPacket
        }
    },
    s2c::{
        S2CPackets,
        status::{
            S2CStatusPackets,
            response::S2CStatusResponsePacket,
            pong::S2CStatusPongPacket
        }
    }
};
use std::borrow::Cow;
use bevy::prelude::*;


pub struct StatusRequest {
    pub peer : Entity
}
impl Request for StatusRequest {
    type Response = S2CStatusResponsePacket<'static>;
}

#[derive(Default)]
pub struct StatusResponsePlugin;
impl Plugin for StatusResponsePlugin {
    fn build(&self, app : &mut App) {
        app.add_observer(respond_to_status_requests);
    }
}
fn respond_to_status_requests(
        recv  : On<PacketRecv>,
    mut cmds  : Commands,
    mut c_req : Callback<StatusRequest>
) {
    if let C2SPackets::Status(C2SStatusPackets::Request(_)) = recv.packet {
        cmds.trigger(PacketSend {
            peer   : recv.peer,
            packet : Some(S2CPackets::Status(S2CStatusPackets::Response(c_req.request(StatusRequest {
                peer : recv.peer
            }))))
        });
    }
}


pub struct AutoStatusResponsePlugin<'l> {
    pub status : Status<'l>
}
impl Plugin for AutoStatusResponsePlugin<'static> {
    fn build(&self, app : &mut App) {
        app
            .insert_resource(AutoStatusResponse(S2CStatusResponsePacket::from(&self.status)))
            .add_callback(auto_respond_to_status_requests);
    }
}
impl Default for AutoStatusResponsePlugin<'_> {
    fn default() -> Self { Self {
        status : Status {
            version               : StatusVersion::default(),
            players               : None,
            motd                  : const { Some(Text { components : Cow::Borrowed(&[ TextComponent {
                content : TextContent::Literal { text : Cow::Borrowed("A Minecraft Server") },
                style   : TextStyle {
                    colour : Rgb::GREY,
                    ..TextStyle::EMPTY
                },
            } ]) }) },
            favicon               : None,
            requires_chat_signing : false,
            prevents_chat_reports : true
        }
    } }
}

#[derive(Resource)]
struct AutoStatusResponse(S2CStatusResponsePacket<'static>);

fn auto_respond_to_status_requests(
    _req   : Req<StatusRequest>,
    status : Res<AutoStatusResponse>
) -> S2CStatusResponsePacket<'static> {
    status.0.clone() // TODO: Use real player count and sample
}



#[derive(Default)]
pub struct AutoPongResponsePlugin;
impl Plugin for AutoPongResponsePlugin {
    fn build(&self, app : &mut App) {
        app.add_observer(respond_to_ping_requests);
    }
}
fn respond_to_ping_requests(
        recv : On<PacketRecv>,
    mut cmds : Commands
) {
    if let C2SPackets::Status(C2SStatusPackets::Ping(C2SStatusPingPacket { timestamp })) = recv.packet {
        cmds.trigger(PacketSend {
            peer   : recv.peer,
            packet : Some(S2CPackets::Status(S2CStatusPackets::Pong(S2CStatusPongPacket { timestamp })))
        });
    }
}
