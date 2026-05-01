use bevy::{input::{keyboard::KeyboardInput, mouse::MouseWheel}, prelude::*, text::{FontSmoothing, LineBreak, TextBounds}};
use bevy::color::palettes::css::*;
// MARK: Keys
pub fn get_keys_pressed(keys: &Res<ButtonInput<KeyCode>>) -> Vec<KeyCode> {
  let mut keys_to_return: Vec<KeyCode> = Vec::new();
  for key in keys.get_just_pressed() {
    keys_to_return.push(*key);
  }
  return keys_to_return;
}
pub fn get_keys_down(keys: &Res<ButtonInput<KeyCode>>) -> Vec<KeyCode> {
  let mut keys_to_return: Vec<KeyCode> = Vec::new();
  for key in keys.get_pressed() {
    keys_to_return.push(*key);
  }
  return keys_to_return;
}
pub fn get_keys_released(keys: &Res<ButtonInput<KeyCode>>) -> Vec<KeyCode> {
  let mut keys_to_return: Vec<KeyCode> = Vec::new();
  for key in keys.get_just_released() {
    keys_to_return.push(*key);
  }
  return keys_to_return;
}
pub fn get_char_keys(keys: &mut MessageReader<KeyboardInput>) -> Vec<String> {
  let mut chars = Vec::new();
  for key in keys.read() {
    match key.logical_key.clone() {
      bevy::input::keyboard::Key::Character(input) => {
        chars.push(input.as_str().to_string());
      }
      _ => {}
    }
  }
  return chars;
}

// MARK: Mouse
pub fn get_mouse_pressed(mouse: &Res<ButtonInput<MouseButton>>) -> Vec<MouseButton> {
  let mut buttons_to_return: Vec<MouseButton> = Vec::new();
  for button in mouse.get_just_pressed() {
    buttons_to_return.push(*button);
  }
  return buttons_to_return;
}
pub fn get_mouse_down(mouse: &Res<ButtonInput<MouseButton>>) -> Vec<MouseButton> {
  let mut buttons_to_return: Vec<MouseButton> = Vec::new();
  for button in mouse.get_pressed() {
    buttons_to_return.push(*button);
  }
  return buttons_to_return;
}
pub fn get_mouse_released(mouse: &Res<ButtonInput<MouseButton>>) -> Vec<MouseButton> {
  let mut buttons_to_return: Vec<MouseButton> = Vec::new();
  for button in mouse.get_just_released() {
    buttons_to_return.push(*button);
  }
  return buttons_to_return;
}
pub fn get_mouse_pos(window: &Window) -> Vector2 {
  if let Some(pos) = window.cursor_position() {
    return Vector2 {x: pos.x, y: pos.y};
  }
  return Vector2 { x: 0.0, y: 0.0 }
}
pub fn set_mouse_pos(position: Vec2, window: &mut Window) {
  window.set_cursor_position(Some(position));
}
pub fn get_mouse_wheel(mouse_wheel: &mut MessageReader<MouseWheel>) -> Vector2 {
  let mut totall_scroll = Vector2::new();
  for event in mouse_wheel.read() {
    totall_scroll += Vector2 {x: event.x, y: event.y};
  }
  return totall_scroll;
}
// MARK: Touch
pub fn touch_drags(touches: &Res<Touches>) -> Vec<(Vec2, Vec2)> {
  let mut drags: Vec<(Vec2, Vec2)> = Vec::new();
  for finger in touches.iter() {
    drags.push((finger.position(), finger.start_position()))
  }
  return drags;
}
pub fn touch_released(touches: &Res<Touches>) -> Vec<Vec2> {
  let mut released: Vec<Vec2> = Vec::new();
  for finger in touches.iter_just_released() {
    released.push(finger.position());
  }
  return released;
}
pub fn touch_pressed(touches: &Res<Touches>) -> Vec<Vec2> {
  let mut pressed: Vec<Vec2> = Vec::new();
  for finger in touches.iter_just_pressed() {
    pressed.push(finger.position());
  }
  return pressed;
}

// MARK: Window
pub fn set_fullscreen(fullscreen: bool, window: &mut Window) {
  if fullscreen {
    window.mode = bevy::window::WindowMode::Fullscreen(MonitorSelection::Current, VideoModeSelection::Current);
  }
  else {
    window.mode = bevy::window::WindowMode::Windowed;
  }
}
pub fn set_fullscreen_borderless(fullscreen: bool, window: &mut Window) {
  if fullscreen {
    window.mode = bevy::window::WindowMode::BorderlessFullscreen(MonitorSelection::Current);
  }
  else {
    window.mode = bevy::window::WindowMode::Windowed;
  }
}
pub fn is_window_focused(window: &Window) -> bool {
  return window.focused;
}
pub fn set_vsync(vsync: bool, window: &mut Window) {
  if vsync {
    window.present_mode = bevy::window::PresentMode::AutoVsync;
  }
  else {
    window.present_mode = bevy::window::PresentMode::AutoNoVsync;
  }
}

// MARK: Draw
pub fn draw_sprite(
  texture: &Texture,
  position: Vector2,
  size: Vector2,
  z: i8,
  window: &Window,
  commands: &mut Commands
) {
  commands.spawn(
    (
      DeleteAfterFrame {},
      Sprite {
        image: texture.image.clone(),
        ..Default::default()
      },
      Transform {
        translation: Vec3 {
          x: position.x - window.width() / 2.0 + size.x / 2.0,
          y: window.height() / 2.0 - position.y - size.y / 2.0,
          z: z as f32
        },
        scale: Vec3 {
          x: size.x / texture.size.x,
          y: size.y / texture.size.y,
          z: 1.0
        },
        ..Default::default()
      }
    )
  );
}
/// Draw a sprite but with extra settings like rotation.
pub fn draw_sprite_ex(
  texture: &Texture,
  position: Vector2,
  rotation: Vector2,
  size: Vector2,
  z: i8,
  window: &Window,
  commands: &mut Commands
) {
  commands.spawn(
    (
      DeleteAfterFrame {},
      Sprite {
        image: texture.image.clone(),
        ..Default::default()
      },
      Transform {
        translation: Vec3 {
          x: position.x - window.width() / 2.0 + size.x / 2.0,
          y: window.height() / 2.0 - position.y - size.y / 2.0,
          z: z as f32
        },
        scale: Vec3 {
          x: size.x / texture.size.x,
          y: size.y / texture.size.y,
          z: 1.0
        },
        rotation: Quat::from_axis_angle(Vec3::Z, f32::atan2(-rotation.y, rotation.x)),
        //rotation: Quat::from_rotation_arc_2d(Vec2::ZERO, rotation.as_vec2()),
        ..Default::default()
      }
    )
  );
}
pub fn draw_rect(
  color: Color,
  position: Vector2,
  size: Vector2,
  z: i8,
  window: &Window,
  commands: &mut Commands
) {
  commands.spawn((
    DeleteAfterFrame {},
    Sprite {
      color,
      ..Default::default()
    },
    Transform {
      translation: Vec3 { x: position.x - window.width() / 2.0 + size.x / 2.0, y: window.height() / 2.0 - position.y - size.y / 2.0, z: z as f32 },
      scale: Vec3 { x: size.x, y: size.y, z: 1.0 },
      ..Default::default()
    }
  ));
}
pub fn draw_text(
  font: &Handle<Font>,
  text: &str,
  position: Vector2,
  size: Vector2,
  color: Srgba,
  font_size: f32,
  z: i8,
  alighment: Justify,
  window: &Window,
  commands: &mut Commands,
) {
  let box_position = Vec2::new(position.x - window.width() / 2.0 + size.x / 2.0, -position.y - size.y / 2.0 + window.height() / 2.0);
  let slightly_smaller_text_font = TextFont {
    font: font.clone(),
    font_size: font_size,
    ..default()
  };

  commands.spawn((
    DeleteAfterFrame {},
    Visibility::Visible,
    Transform::from_translation(box_position.extend(z as f32)),
    children![(
      Text2d::new(text),
      slightly_smaller_text_font.clone()
        .with_font_smoothing(FontSmoothing::None),
      TextLayout::new(alighment, LineBreak::WordBoundary),
      TextBounds::from(size.as_vec2()),
      Transform::from_translation(Vec3{x: 0.0, y: 0.0, z: z as f32}),
      TextColor(Color::Srgba(color)),
    )],
  ));
}
pub fn draw_text_2(
  font: &Handle<Font>,
  text: &str,
  position: Vector2,
  size: Vector2,
  color: Srgba,
  font_size: f32,
  z: i8,
  alighment: Justify,
  window: &Window,
  commands: &mut Commands,
) {
  let box_position = Vec2::new(position.x - window.width() / 2.0 + size.x / 2.0, -position.y - size.y / 2.0 + window.height() / 2.0);
  let slightly_smaller_text_font = TextFont {
    font: font.clone(),
    font_size: font_size,
    ..default()
  };

  commands.spawn((
    DeleteAfterFrame {},
    Visibility::Visible,
    Transform::from_translation(box_position.extend(z as f32)),
    children![(
      Text2d::new(text),
      slightly_smaller_text_font.clone()
        .with_font_smoothing(FontSmoothing::None),
      TextLayout::new(alighment, LineBreak::WordBoundary),
      TextBounds::from(size.as_vec2()),
      Transform::from_translation(Vec3{x: 0.0, y: 0.0, z: z as f32}),
      TextColor(Color::Srgba(color)),
    )],
  ));
}
pub fn draw_line(
  start: Vector2,
  end: Vector2,
  thickness: f32,
  color: Srgba,
  z: i8,
  window: &Window,
  commands: &mut Commands,
) {
  let difference = end - start;
  let magnitude = difference.magnitude();
  let angle = difference.y.atan2(difference.x);
  let center = (start + end) / 2.0;

  commands.spawn((
    DeleteAfterFrame {},
    Sprite {
      color: Color::Srgba(color),
      ..Default::default()
    },
    Transform {
      translation: Vec3 {
        x: center.x - window.width() / 2.0,
        y: window.height() / 2.0 - center.y,
        z: z as f32,
      },
      rotation: Quat::from_rotation_z(-angle),
      scale: Vec3 { x: magnitude, y: thickness, z: 1.0 },
    },
  ));
}

pub fn clear_background(
  color: Srgba,
  window: &Window,
  commands: &mut Commands,
) {
  commands.spawn((
    DeleteAfterFrame {},
    Sprite {
      color: Color::Srgba(color),
      ..Default::default()
    },
    Transform {
      translation: Vec3 { x: 0.0, y: 0.0, z: -129.0 },
      scale: Vec3 { x: window.width(), y: window.height(), z: -129.0 },
      ..Default::default()
    }
  ));
}

/// Component added to any entity that should be deleted
/// at the beginning of the next frame.
#[derive(Component, Debug)]
pub struct DeleteAfterFrame {}

// MARK: Texture
#[derive(Clone, Debug, PartialEq)]
pub struct Texture {
  pub image: Handle<Image>,
  pub size: Vec2,
}
impl Texture {
  /// Returns the width (x) divided by the height(y) of the image.
  pub fn aspect_ratio(&self) -> f32 {
    return self.size.x / self.size.y;
  }
}



#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector2 {
  pub x: f32,
  pub y: f32,
}
impl Vector2 {
  pub fn normalize(&self) -> Vector2 {
    let magnitude: f32 = self.magnitude();
    if magnitude == 0.0 {
      return Vector2 {x: 0.0, y: 0.0};
    }
    return Vector2 {
      x: self.x / magnitude,
      y: self.y / magnitude,
    };
  }
  pub fn magnitude(&self) -> f32 {
    return Vector2::distance(Vector2 { x: 0.0, y: 0.0 }, *self);
  }
  pub fn as_vec2(&self) -> Vec2 {
    return Vec2 { x: self.x, y: self.y };
  }
  pub fn new() -> Vector2 {
    return Vector2 {x: 0.0, y: 0.0};
  }
  pub fn distance(vec1: Vector2, vec2: Vector2) -> f32 {
    return f32::sqrt(f32::powi(vec1.x - vec2.x, 2) + f32::powi(vec1.y - vec2.y, 2))
  }
  /// vec2 - vec1
  /// TO DO: Phase out this function
  pub fn difference(vec1: Vector2, vec2: Vector2) -> Vector2 {
    return Vector2 {
      x: vec2.x - vec1.x,
      y: vec2.y - vec1.y,
    };
  }
  pub fn from(vec2: Vec2) -> Vector2 {
    return Vector2 { x: vec2.x, y: vec2.y };
  }
  pub fn clean(&mut self) {
    self.x.clean();
    self.y.clean();
  }
}
use std::ops;
// Add Vector2 to Vector2
impl ops::Add<Vector2> for Vector2 {
  type Output = Vector2;
  fn add(self, other: Vector2) -> Vector2 {
    let result: Vector2 = Vector2 {
      x: self.x + other.x,
      y: self.y + other.y,
    };
    result
  }
}
// Add Vector2 to Vector2
impl ops::AddAssign<Vector2> for Vector2 {
  fn add_assign(&mut self, other: Vector2) -> () {
    *self = Vector2 {
      x: self.x + other.x,
      y: self.y + other.y,
    };
  }
}
// Add Vector2 to Vector2
impl ops::SubAssign<Vector2> for Vector2 {
  fn sub_assign(&mut self, other: Vector2) -> () {
    *self = Vector2 {
      x: self.x - other.x,
      y: self.y - other.y,
    };
  }
}
// Substract Vector2 to Vector2
impl ops::Sub<Vector2> for Vector2 {
  type Output = Vector2;
  fn sub(self, other: Vector2) -> Vector2 {
    let result: Vector2 = Vector2 {
      x: self.x - other.x,
      y: self.y - other.y,
    };
    result
  }
}
// Multiply Vector2 by f32
impl ops::Mul<f32> for Vector2 {
  type Output = Vector2;
  fn mul(self, other: f32) -> Vector2 {
    let result: Vector2 = Vector2 {
      x: self.x * other,
      y: self.y * other,
    };
    result
  }
}
// Divide Vector2 by f32
impl ops::Div<f32> for Vector2 {
  type Output = Vector2;
  fn div(self, other: f32) -> Vector2 {
    let result: Vector2 = Vector2 {
      x: self.x / other,
      y: self.y / other,
    };
    result
  }
}
pub trait ExtrasF32 {
  fn sign(&self) -> f32;
  fn clean(&mut self);
}
// MARK: Extras (f32)
impl ExtrasF32 for f32 {
  /// Same as signum but returns 0 if the number is 0.
  fn sign(&self) -> f32 {
    let mut sign: f32 = 0.0;

    if self > &0.0 {
      sign = 1.0;
    }

    if self < &0.0 {
      sign = -1.0;
    }

    return sign;
  }

  /// If the number is NaN or infinite, set it to 0.
  fn clean(&mut self) {
    if self.is_nan() || self.is_infinite() {
      *self = 0.0;
    }
  }
}




// MARK: Buttons & fluff
pub struct Button {
  pub position:  Vector2,
  pub size:      Vector2,
  pub text:      String,
  pub font_size: f32,
  clickable:     bool,
}
impl Button {
  pub fn new(position: Vector2, size: Vector2, text: &str, font_size: f32) -> Button {
    return Button {
      position,
      size,
      text: text.to_string(),
      font_size,
      clickable: true,
    }
  }
  pub fn draw(&mut self, vh: f32, clickable: bool, z: i8, font: &Handle<Font>, window: &Window, commands: &mut Commands) {
    self.clickable = clickable;
    let position = self.position;
    let size = self.size;
    let text = self.text.as_str();
    let font_size = self.font_size;
    draw_rect(Color::Srgba(BLUE), position, size, z, window, commands);
    let inner_shrink: f32 = 1.0 * vh;
    draw_rect(Color::Srgba(SKY_BLUE), position + Vector2{x: inner_shrink, y: inner_shrink}, size - Vector2{x:  inner_shrink*2.0, y: inner_shrink*2.0}, z+1, window, commands);
    //draw_text(&font, text, Vector2 {x: position.x + 1.0*vh, y: position.y}, size, BLACK, font_size, z+3, Justify::Left, window, commands);
    draw_text(&font, text, Vector2 {x: position.x, y: position.y + size.y * 0.5 - font_size * 0.6}, size, BLACK, font_size, z+3, Justify::Center, window, commands);
    let mouse: Vector2 = get_mouse_pos(&window);
    if self.clickable {
      if mouse.x > position.x && mouse.x < (position.x + size.x) {
        if mouse.y > position.y && mouse.y < (position.y + size.y) {
          draw_rect(Color::Srgba(GRAY), position, size, z+2, window, commands);
          //draw_text(&font, text, Vector2 { x: position.x + 1.0*vh + 10.0, y: position.y + size.y * 0.65 }, size, font_size, z, window, commands);
        }
      }
    }
  }
  pub fn is_down(&self, window: &Window, mouse_keys: &Res<ButtonInput<MouseButton>>) -> bool {
    let mouse: Vector2 = get_mouse_pos(window);
    if mouse.x > self.position.x && mouse.x < (self.position.x + self.size.x) {
      if mouse.y > self.position.y && mouse.y < (self.position.y + self.size.y) {
        if get_mouse_down(mouse_keys).contains(&MouseButton::Left) {
          return true & self.clickable;
        }
      }
    }
    return false;
  }
  pub fn was_pressed(&self, window: &Window, mouse_keys: &Res<ButtonInput<MouseButton>>) -> bool {
    let mouse: Vector2 = get_mouse_pos(window);
    if mouse.x > self.position.x && mouse.x < (self.position.x + self.size.x) {
      if mouse.y > self.position.y && mouse.y < (self.position.y + self.size.y) {
        if get_mouse_pressed(mouse_keys).contains(&MouseButton::Left) {
          return true & self.clickable;
        }
      }
    }
    return false;
  }
  pub fn was_released(&self, window: &Window, mouse_keys: &Res<ButtonInput<MouseButton>>) -> bool {
    let mouse: Vector2 = get_mouse_pos(window);
    if mouse.x > self.position.x && mouse.x < (self.position.x + self.size.x) {
      if mouse.y > self.position.y && mouse.y < (self.position.y + self.size.y) {
        if get_mouse_released(mouse_keys).contains(&MouseButton::Left) {
          return true & self.clickable;
        }
      }
    }
    return false;
  }
}


use bevy::audio::Volume;

pub fn play_sound(sound: String, commands: &mut Commands, asset_server: AssetServer, volume: f32) {
  // doesn't delete itself btw the way
  let audio = asset_server.load(sound);
  commands.spawn(
    (AudioPlayer::new(
      audio
      ),
      PlaybackSettings {
        mode: bevy::audio::PlaybackMode::Despawn,
        volume: Volume::Linear(volume),
        ..Default::default()
      },
    )
  );
}