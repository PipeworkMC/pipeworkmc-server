pub mod peer;


pub mod prelude {

    bevy_app::plugin_group! {
        #[derive(Debug)]
        pub struct DefaultPlugins {

            bevy_app:::ScheduleRunnerPlugin,
            #[cfg(feature = "hotpatching")]
            bevy_app::hotpatch:::HotPatchPlugin,

            crate::peer:::PeerListenerPlugin,
            crate::peer:::StatusResponsePlugin,
            crate::peer:::AutoStatusResponsePlugin,
            crate::peer:::AutoPongResponsePlugin

        }
    }

    pub use pipeworkmc_data::{
        server_status::{
            Status,
            StatusVersion,
            StatusPlayers,
            StatusPlayer,
            StatusPlayerName
        },
        colour::{
            Rgb,
            Argb
        },
        text::{
            Text,
            TextComponent,
            TextContent,
            TextStyle,
            TextFormatted as _
        }
    };

    /// Bevy
    pub mod bevy {
        pub use bevy_app as app;
        pub use bevy_callback as callback;
        pub use bevy_ecs as ecs;
        pub use bevy_tasks as tasks;
        /// Bevy prelude.
        pub mod prelude {
            pub use bevy_app::prelude::*;
            pub use bevy_callback::prelude::*;
            pub use bevy_ecs::prelude::*;
            pub use bevy_tasks::prelude::*;
        }
    }
    pub use bevy_app::PluginGroup as _;

    /// Shorthand for [`Default::default`].
    #[inline]
    pub fn default<D>() -> D
    where
        D : Default
    { D::default() }

}
