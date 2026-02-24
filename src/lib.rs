#![allow(unused_imports)]
use bevy::prelude::*;

mod plugins;
mod screens;

mod prelude {
    pub use super::*;
    pub use {
        // components::*, 
        plugins::*, 
        // resources::*, 
        // styles::*, 
        // utils::*
    };
}

pub struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(DefaultPlugins);
        app.add_plugins((
            #[cfg(feature = "dev")]
            plugins::debug::plugin,
            screens::plugin,
        ));
    }
}

