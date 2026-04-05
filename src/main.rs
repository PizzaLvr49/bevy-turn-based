#![allow(clippy::type_complexity)]

use bevy::prelude::*;

mod fight;

fn main() -> AppExit {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(fight::FightPlugin)
        .run()
}
