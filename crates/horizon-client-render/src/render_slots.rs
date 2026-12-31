//! Engine-owned frame data and load-time render dispatch slots.
use crate::render_geometry::{EntitySpan, Vertex};
pub use crate::render_views::{
    WorldView, WorldViewDrawn, WorldViewRefusal, WorldViewRefusalReason, WorldViews,
};
use glam::{DVec3, Mat4, Vec3};
use std::sync::OnceLock;

/// The celestial sky (sun, moon, stars).
pub mod celestial_sky;
/// What a mod pass drawing the world is given.
pub struct WorldDrawn<'a> {
    /// The device.
    pub device: &'a wgpu::Device,
    /// The queue.
    pub queue: &'a wgpu::Queue,
    /// The command encoder.
    pub encoder: &'a mut wgpu::CommandEncoder,
    /// The colour target.
    pub color: &'a wgpu::Texture,
    /// Its view.
    pub color_view: &'a wgpu::TextureView,
    /// Its format.
    pub color_format: wgpu::TextureFormat,
    /// Its size.
    pub size: [u32; 2],
    /// The depth target's view.
    pub depth: &'a wgpu::TextureView,
    /// The depth target's size.
    pub depth_size: [u32; 2],
    /// The camera's view-projection.
    pub view_proj: Mat4,
    /// The jittered view-projection (TAA).
    pub jittered: Mat4,
    /// The camera position.
    pub camera: DVec3,
    /// The entity vertices.
    pub entities: &'a [Vertex],
    /// The entity spans.
    pub spans: &'a [EntitySpan],
    /// Entity motion: id and previous position.
    pub motion: &'a [(u32, u64)],
    /// The block atlas, when there is one.
    pub atlas: Option<&'a wgpu::Texture>,
    /// The quad index buffer.
    pub quad_indices: &'a wgpu::Buffer,
    /// The block sprite arrays.
    pub block_sprites: BlockSpriteArrays<'a>,
    /// The environment values.
    pub look: WorldLook,
}
/// The sky, fog, light and water the frame was drawn under: the environment values the world's
/// shaders (and a shader pack's uniforms) are built from, for a mod pass that should match them.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldLook {
    /// The sky's and the fog's colours, 0 to 1 as vanilla gives them (sRGB-encoded, not linear),
    /// alpha 1 (`Globals::fog_color` for
    /// `fog_color`: water's or lava's fog when the camera is in it).
    pub sky_color: [f32; 4],
    /// The fog's colour.
    pub fog_color: [f32; 4],
    /// The fog's distances in blocks: the environment's start and end, the render distance's
    /// start and end (`Globals::fog`, what terrain.wgsl's `apply_fog` mixes).
    pub fog: [f32; 4],
    /// Unit world directions toward the sun, the moon, and the body that lights the frame (the
    /// sun by day, the moon by night), turned by the shader pack's `sunPathRotation` when one is
    /// on.
    pub sun_direction: Vec3,
    /// The direction to the moon.
    pub moon_direction: Vec3,
    /// The direction to the body that lights the frame.
    pub light_direction: Vec3,
    /// The sun's place in the day, as packs' `sunAngle`: 0 at sunrise, 0.25 at noon, 0.5 at
    /// sunset.
    pub sun_angle: f32,
    /// How much sky light the frame has (0 to 1) and its colour; the ambient light's colour and
    /// the block light's tint.
    pub sky_light_factor: f32,
    /// The sky light's colour.
    pub sky_light_color: [f32; 3],
    /// The ambient light's colour.
    pub ambient_light_color: [f32; 3],
    /// The block light's tint.
    pub block_light_tint: [f32; 3],
    /// The sunrise or sunset glow (alpha 0 when none) and how bright the stars are.
    pub sunrise_color: [f32; 4],
    /// How bright the stars are.
    pub star_brightness: f32,
    /// The camera is under water, and water's fog colour.
    pub underwater: bool,
    /// Water's fog colour.
    pub water_fog_color: [f32; 3],
    /// Night vision's strength, 0 to 1.
    pub night_vision: f32,
    /// A shader pack drew the frame: its own sky, fog, lighting and tonemap are in `color`, and
    /// the values above are what its uniforms were built from.
    pub shader_pack: bool,
}
/// The block atlas's texture views and samplers.
pub struct BlockSpriteArrays<'a> {
    /// One view per sprite layer.
    pub views: &'a [wgpu::TextureView],
    /// The layer count per view.
    pub split: u32,
    /// The sprite size.
    pub size: u32,
    /// The nearest sampler.
    pub nearest: &'a wgpu::Sampler,
    /// The filtered sampler.
    pub filtered: &'a wgpu::Sampler,
}
/// What a mod pass drawing the hand is given.
pub struct HandDrawn<'a> {
    /// The device.
    pub device: &'a wgpu::Device,
    /// The queue.
    pub queue: &'a wgpu::Queue,
    /// The command encoder.
    pub encoder: &'a mut wgpu::CommandEncoder,
    /// The colour target.
    pub color: &'a wgpu::Texture,
    /// Its view.
    pub color_view: &'a wgpu::TextureView,
    /// Its format.
    pub color_format: wgpu::TextureFormat,
    /// Its size.
    pub size: [u32; 2],
    /// The hand's vertices.
    pub hand: &'a [Vertex],
    /// The camera's view-projection.
    pub view_proj: Mat4,
    /// The camera position.
    pub camera: DVec3,
    /// The block atlas, when there is one.
    pub atlas: Option<&'a wgpu::Texture>,
    /// The quad index buffer.
    pub quad_indices: &'a wgpu::Buffer,
}
#[derive(Default)]
/// What the frame needs from the provider.
pub struct RenderNeeds {
    /// Whether entity spans are needed.
    pub entity_spans: bool,
    /// Whether the world's depth is needed.
    pub world_depth: bool,
}
/// Installed once by the rendering provider before startup. Dispatch never allocates.
pub struct Slots {
    /// Gathers the requested world views.
    pub world_views: fn(&mut WorldViews),
    /// Whether a mod hooks the views.
    pub world_views_hooked: fn() -> bool,
    /// Called after a world view is drawn.
    pub world_view_drawn: for<'a> fn(&mut WorldViewDrawn<'a>),
    /// Draws the world.
    pub world_drawn: for<'a> fn(&mut WorldDrawn<'a>),
    /// Draws the hand.
    pub hand_drawn: for<'a> fn(&mut HandDrawn<'a>),
    /// Reports what the frame needs.
    pub render_needs: fn(&mut RenderNeeds),
    /// Whether a mod hooks the world draw.
    pub world_drawn_hooked: fn() -> bool,
    /// Whether a mod hooks the hand draw.
    pub hand_drawn_hooked: fn() -> bool,
}
static SLOTS: OnceLock<Slots> = OnceLock::new();
/// Installs the slots once.
pub fn install(slots: Slots) {
    let _ = SLOTS.set(slots);
}
/// Runs the installed world draw.
pub fn world_drawn(world: &mut WorldDrawn<'_>) {
    if let Some(s) = SLOTS.get() {
        (s.world_drawn)(world);
    }
}
/// Runs the installed hand draw.
pub fn hand_drawn(hand: &mut HandDrawn<'_>) {
    if let Some(s) = SLOTS.get() {
        (s.hand_drawn)(hand);
    }
}
/// What the frame needs.
pub fn needs() -> RenderNeeds {
    let mut n = RenderNeeds::default();
    if let Some(s) = SLOTS.get() {
        (s.render_needs)(&mut n);
    }
    n
}
/// Whether a mod hooks the world draw.
pub fn world_drawn_hooked() -> bool {
    SLOTS.get().is_some_and(|s| (s.world_drawn_hooked)())
}
/// Whether a mod hooks the hand draw.
pub fn hand_drawn_hooked() -> bool {
    SLOTS.get().is_some_and(|s| (s.hand_drawn_hooked)())
}

/// Gather the provider's requested views, each taken or refused as it is pushed.
/// Gathers the provider's requested views.
pub fn world_views(views: &mut WorldViews) {
    if let Some(s) = SLOTS.get() {
        (s.world_views)(views);
    }
}
/// Whether a mod hooks the views.
pub fn world_views_hooked() -> bool {
    SLOTS.get().is_some_and(|s| (s.world_views_hooked)())
}
/// Runs the installed view-drawn hook.
pub fn world_view_drawn(view: &mut WorldViewDrawn<'_>) {
    if let Some(s) = SLOTS.get() {
        (s.world_view_drawn)(view);
    }
}
