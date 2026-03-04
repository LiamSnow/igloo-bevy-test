use bevy::app::ScheduleRunnerPlugin;
use bevy::prelude::*;
use std::time::Duration;
use tokio::runtime::Runtime;

#[derive(Component)]
struct Person;

#[derive(Component)]
struct Name(String);

fn main() {
    // multi-threaded rt _probably_ not needed?
    // maybe 1 tokio thread, 1 bevy thread is good?
    let rt = Runtime::new().unwrap();
    // lets bevy systems simply call `tokio::spawn(..)`
    let _guard = rt.enter();

    let period = Duration::from_secs_f64(1.0 / 20.0);

    // single-threaded mode, so Bevy only runs here
    // I think this will be fine for most of use cases because most smart homes
    // have relatively few entities and simple + few systems
    App::new()
        .add_plugins(MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(period)))
        .add_systems(Startup, add_people)
        .add_systems(Update, greet_people)
        .run();
}

fn add_people(mut commands: Commands) {
    commands.spawn((Person, Name("Elaina Proctor".to_string())));
    commands.spawn((Person, Name("Renzo Hume".to_string())));
    commands.spawn((Person, Name("Zayna Nieves".to_string())));
}

fn greet_people(query: Query<&Name, With<Person>>) {
    for name in &query {
        println!("hello {}!", name.0);
    }
}
