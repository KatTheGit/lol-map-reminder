#![windows_subsystem = "windows"]

use std::time::Instant;

use lol_reminder::bevy_immediate::*;
use lol_reminder::bevy_immediate::Button;
use bevy::{/*input::{keyboard::KeyboardInput, mouse::MouseWheel},*/ prelude::*, color::palettes::css::*};

#[bevy_main]
fn main() {
  App::new()
    .add_systems(Startup, setup)
    .add_systems(PreUpdate, sprite_clearer)
    //.add_systems(PostUpdate, exit_catcher)
    .add_systems(Update, main_thread)
    .add_plugins(
      DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
          title: "LOL Map Reminder".into(),
          name: Some("ornithopter747.lolmapreminder".into()),
          //resolution: WindowResolution::new(720, 480),
          //#[cfg(target_os="android")]
          //mode: bevy::window::WindowMode::Windowed,
          present_mode: bevy::window::PresentMode::Immediate, // vsync fucking sucks
          ..default()
        }),
        ..default()
      })
    )
    .run();
}

pub fn main_thread(
  mut com: Commands,
  data: Option<ResMut<ProgData>>,
  asset_server: Res<AssetServer>,
  //time: Res<Time>,
  mut window: Query<&mut Window>,
  //mut cam: Query<&mut Camera2d>,
  //k: Res<ButtonInput<KeyCode>>,
  m: Res<ButtonInput<MouseButton>>,
  //mut ki: MessageReader<KeyboardInput>,
  //mut mw: MessageReader<MouseWheel>,
  //t: Res<Touches>,
  //mut exit: MessageWriter<AppExit>,
) {
  if let Some(mut data) = data {
  

    // UI
    let font = asset_server.load("Roboto-Mono.ttf");
    let vh = 5.0;
    
    let /*mut*/ win = window.single_mut().expect("oops");
    clear_background(WHITE, &win, &mut com);
    
    let font_size = 30.0;
    let mut up_button = Button::new(Vector2 { x: 400.0, y: 100.0 }, Vector2 { x: 50.0, y: 50.0 }, "/\\", font_size);
    up_button.draw(vh, true, 0, &font, &win, &mut com);
    let mut down_button = Button::new(Vector2 { x: 100.0, y: 100.0 }, Vector2 { x: 50.0, y: 50.0 }, "\\/", font_size);
    down_button.draw(vh, true, 0, &font, &win, &mut com);
    let text = format!("delay: {}s", data.delay);
    draw_text(&font, &text, Vector2 {x: 150.0, y: 100.0}, Vector2 {x: 250.0, y: 100.0}, BLACK, font_size, 0, Justify::Center, &win, &mut com);

    if up_button.was_released(&win, &m) {
      data.delay += 1
    }
    if down_button.was_released(&win, &m) {
      if data.delay > 1 {
        data.delay -= 1
      }
    }

    let mut vol_up_button = Button::new(Vector2 { x: 400.0, y: 300.0 }, Vector2 { x: 50.0, y: 50.0 }, "/\\", font_size);
    vol_up_button.draw(vh, true, 0, &font, &win, &mut com);
    let mut vol_down_button = Button::new(Vector2 { x: 100.0, y: 300.0 }, Vector2 { x: 50.0, y: 50.0 }, "\\/", font_size);
    vol_down_button.draw(vh, true, 0, &font, &win, &mut com);
    let text = format!("vol: {}%", (data.volume*100.0) as u8);
    draw_text(&font, &text, Vector2 {x: 150.0, y: 300.0}, Vector2 {x: 250.0, y: 100.0}, BLACK, font_size, 0, Justify::Center, &win, &mut com);

    if vol_up_button.was_released(&win, &m) {
      if data.volume < 1.0 {
        data.volume += 0.1
      }
    }
    if vol_down_button.was_released(&win, &m) {
      if data.volume > 0.1 {
        data.volume -= 0.1
      }
    }


    // SOUNDS

    if data.timer.elapsed().as_secs_f64() > data.delay as f64 {
      data.timer = Instant::now();
      play_sound("ping.ogg".to_string(), &mut com, asset_server.clone(), data.volume);
    }


  }
}


// MARK: Clearer
fn sprite_clearer(mut commands: Commands, query: Query<Entity, With<DeleteAfterFrame>>) {
  for entity in query {    
    commands.entity(entity).despawn();
  }
}

// MARK: Setup
fn setup(mut commands: Commands) {
  commands.init_resource::<ProgData>();
  commands.spawn(Camera2d);
}

#[derive(Resource)]
pub struct ProgData {
  pub timer: Instant,
  pub running: bool,
  pub delay: u8,
  pub volume: f32,
}
impl Default for ProgData {
  fn default() -> ProgData {
    return ProgData {
      timer: Instant::now(),
      running: false,
      delay: 10,
      volume: 0.5,
    };
  }
}