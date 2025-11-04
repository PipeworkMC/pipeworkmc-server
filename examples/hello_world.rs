#![allow(missing_docs)]


use pipeworkmc_server::prelude::*;
use core::time::Duration;
use bevy::{
    prelude::*,
    app::ScheduleRunnerPlugin,
};


fn main() -> AppExit {
    let plugins = DefaultPlugins;
    #[cfg(debug_assertions)]
    let plugins = plugins.set(ScheduleRunnerPlugin::run_loop(Duration::from_millis(1)));

    App::new()
        .add_plugins(plugins)
        .run()
}
