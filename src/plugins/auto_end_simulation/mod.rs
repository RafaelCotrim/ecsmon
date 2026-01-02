pub mod plugin {
    use bevy::app::{Last, Plugin};

    use super::systems::*;

    pub struct AutoEndSimulationPlugin;

    impl Plugin for AutoEndSimulationPlugin {
        fn build(&self, app: &mut bevy::app::App) {
            app.add_systems(Last, exit_after_time);
        }
    }
}

pub mod systems {
    use bevy::{diagnostic::FrameCount, prelude::*};

    use crate::{components::prelude::Agent, resources::configuration::SimulationConfiguration};

    pub fn exit_when_no_agents(
        mut app_exit_events: EventWriter<AppExit>,
        agents: Query<Entity, With<Agent>>,
    ) {
        if agents.iter().len() == 0 {
            app_exit_events.write(AppExit::Success);
        }
    }

    pub fn exit_after_time(mut app_exit_events: EventWriter<AppExit>, frames: Res<FrameCount>, config: Res<SimulationConfiguration>) {
        
        if frames.0 as f32 * config.simulation_time_step >= 300.0 {
            app_exit_events.write(AppExit::Success);
        }
    }
}
