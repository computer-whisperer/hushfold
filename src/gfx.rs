//! wgpu renderer: instanced boxes and meshes (opaque, translucent, moonbeams),
//! lettering, bloom, tonemap, egui.

pub mod books;
pub mod mesh;

use crate::text::{self, Glyph};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Quat, Vec3, Vec4};
use std::marker::PhantomData;
use std::sync::Arc;
use wgpu::util::DeviceExt;
use winit::window::Window;

pub mod crane;

pub mod kind {
    pub const PLAIN: u32 = 0;
    /// Its grain runs along the piece's longest side; round on a round mesh (a ring, a
    /// wheel, a squat turning: two sides alike and the third shorter).
    pub const WOOD: u32 = 1;
    /// A book, its box the envelope of boards, spine and page block; drawn in a
    /// pipeline of its own (`fs_book`) from the library's book table (`books`). The
    /// colour is the series', w the series' index (its record in the table). param:
    /// spine pattern in bits 0..3, trim (tooling: 0 old gold, 1 bright gold, 2 silver,
    /// 3 blind) in 4..5, volume in 8..15, and from bit 16 flags: 1 the active book in
    /// hand, 2 loose, then its department in bits 2..6 and category in 7..14 (for the
    /// Seeker's Lens). Bit 31 is the shader's own: set for books modelled in the round.
    pub const BOOK: u32 = 2;
    pub const FLOOR: u32 = 3;
    /// Dressed stone, its courses laid in world space (so neighbouring pieces line up),
    /// wrapping round a round mesh (a column, a drum); the colour is the stone's. param: 0 ashlar in dark mortar, 1 polished marble in
    /// big slabs, clouded and veined, the room dimly in it, 2 brick in pale mortar (a
    /// brick red, each brick its own fired tone).
    pub const STONE: u32 = 4;
    pub const EMISSIVE: u32 = 5;
    pub const GHOST: u32 = 6;
    pub const RUG: u32 = 7;
    pub const PLAQUE: u32 = 8;
    /// A leaded window, the moonlit night beyond it (lit by it, not by the room): color
    /// the glass's glow, and in w how bright. param 1: a skylight, the real night sky
    /// through it with the moon and stars, seen along the eye's ray; param 3: the same
    /// without leading (an eyepiece's field).
    pub const GLASS: u32 = 9;
    pub const VEIL: u32 = 10;
    pub const SHAFT: u32 = 11;
    /// Plain paper: cream, glowing in color.rgb by color.w.
    pub const PAPER: u32 = 12;
    /// Brass, iron, silver: the colour is the metal's. Grey metals come out rough,
    /// bright or coloured ones polished. param 1: aged (verdigris on warm metals, rust
    /// on grey ones).
    pub const METAL: u32 = 13;
    /// Banners, upholstery, curtains. Thin upright pieces hang in folds, others are
    /// stuffed like cushions. param: 0 plain, else a trim colour in the low 24 bits
    /// (r | g << 8 | b << 16, like RUG) as a border band, and bits 24..25 a pattern in
    /// it: 1 stripes, 2 diamonds.
    pub const CLOTH: u32 = 14;
    /// Leaves and stems: a thin flat box is a blade, a long thin one a stem, anything
    /// bigger a mass of foliage. Light behind shines through.
    pub const LEAF: u32 = 15;
    /// Gems and glass: color.w is how brightly it glows from inside (0 for plain glass).
    /// A box's edges are bevelled; a mesh is cut in facets.
    pub const CRYSTAL: u32 = 16;
    /// Maps, charts, scrolls; the colour is the paper's. param picks the ink on its
    /// broad faces: 0 writing, 1 a map, 2 a star chart, 3 none, 4 sheet music, 5 a coat
    /// of arms. A thick box shows a rolled scroll's turns at its ends.
    pub const PARCHMENT: u32 = 17;
    /// A part of a folded-paper bird, drawn from its own mesh (see `crane`). param:
    /// bits 4..7 the print on the sheet (a `crane::Print`), 8..31 the paper's tint (r |
    /// g << 8 | b << 16); color: the glow inside it, and its strength in w.
    pub const CRANE: u32 = 18;
    /// Clear glass (jars, bell jars, glazed doors, a lamp's chimney), drawn in the
    /// translucent pass (`Library::translucent`): the room reflected in it and the
    /// lights' highlights, more at grazing angles. color: its tint, and in w how much of
    /// what is behind it it hides (0.05 to 0.3).
    pub const CLEAR: u32 = 19;
    /// Flames, drawn in the translucent pass (`Library::translucent`) as light only, so
    /// they bloom; up the piece's local y, filling its box (a box, or any mesh round
    /// it), soft where they meet what is in them. color: the flame's colour (amber,
    /// say 1.0, 0.6, 0.28), w its brightness (2 to 4). param: 0 a candle's or a lamp's
    /// flame, a teardrop the same from every side, a blue foot and a gold heart, its tip
    /// swaying (a box about 2.5 x 6 x 2.5 cm, its foot on the wick); 1 a hearth's or a
    /// brazier's fire, tongues rising from the box's floor and thinning to tips,
    /// fullest in its middle (a box over the logs, a little taller than wide). Light
    /// the room with a `LightKind::Flicker` light by it.
    pub const FIRE: u32 = 20;
    /// Smoke, steam, cloud and rain, drawn in the translucent pass
    /// (`Library::translucent`): soft, see-through, stirring in itself, soft where it
    /// meets what is behind or in it, lit by the room and its lights. color: its colour,
    /// w its density (0.3 to 1). param: 0 smoke or steam rising, the ellipsoid in the
    /// box, thinning as it goes up (a tall box over the cup or chimney); 1 cloud, the
    /// ellipsoid in the box billowing slowly, darker underneath (puffs of a few boxes or
    /// spheres overlapping make a cloud); 2 rain falling, streaks through the whole box.
    pub const MIST: u32 = 21;
    /// A thin flat piece cut through in a pattern, the holes cut out (a pipeline of its
    /// own), across the plane of its two longer sides, at a fixed size in metres (so a
    /// bigger piece has more of it). color: its colour; grilles, and bright pieces of
    /// the others (brass, gilt), are metal. param: 0 a spray of leaves on winding stems
    /// (light through them; no frame), 1 a grille of upright bars 4.5 cm apart with
    /// rails, 2 scrolled fretwork (interlaced rings, 10 cm), 3 a lattice of diagonal
    /// laths; all but the leaves in a frame round the edge.
    pub const FRET: u32 = 22;

    /// Whether instances of kind `k` are drawn in the translucent pass.
    pub fn translucent(k: u32) -> bool {
        matches!(k, CLEAR | FIRE | MIST)
    }

    /// Whether instances of kind `k` glow by their colour's w (and so can be dimmed
    /// and kindled: `celebrate::Change::Kindles`).
    pub fn glows(k: u32) -> bool {
        matches!(k, EMISSIVE | GLASS | PAPER | CRYSTAL | FIRE)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug)]
pub struct Inst {
    pub pos: [f32; 3],
    pub kind: u32,
    pub rot: [f32; 4],
    pub scale: [f32; 3],
    pub param: u32,
    pub color: [f32; 4],
    /// What it is drawn as (`mesh`): the box unless shaped.
    pub mesh: u32,
    /// How far it has been carried from where it was laid down (a mover's part,
    /// posed), so its grain, facets and leaves stay where they were on it; nothing
    /// else moves.
    pub moved: [f32; 3],
}

/// Whether `i` shows the night sky (`kind::GLASS` param 1), drawn in a pipeline of its
/// own.
fn sky(i: &Inst) -> bool {
    i.kind == kind::GLASS && i.param & 1 == 1
}

impl Inst {
    pub fn new(pos: Vec3, rot: Quat, scale: Vec3, kind: u32, color: [f32; 4], param: u32) -> Self {
        Self {
            pos: pos.into(),
            kind,
            rot: rot.into(),
            scale: scale.into(),
            param,
            color,
            mesh: mesh::BOX,
            moved: [0.0; 3],
        }
    }

    /// Drawn as `mesh` (its bounds are the box) rather than the box.
    pub fn shaped(self, mesh: u32) -> Self {
        Self { mesh, ..self }
    }

    /// Axis-aligned box from its centre and full size.
    pub fn aabox(center: Vec3, size: Vec3, kind: u32, rgb: [f32; 3]) -> Self {
        Self::new(center, Quat::IDENTITY, size, kind, [rgb[0], rgb[1], rgb[2], 1.0], 0)
    }

    /// Axis-aligned box from min/max corners.
    pub fn minmax(min: Vec3, max: Vec3, kind: u32, rgb: [f32; 3]) -> Self {
        Self::aabox((min + max) * 0.5, max - min, kind, rgb)
    }

    /// Its corners, if its rotation only swaps or flips axes.
    pub fn axis_box(&self) -> Option<(Vec3, Vec3)> {
        let m = glam::Mat3::from_quat(Quat::from_array(self.rot));
        let square = (m.to_cols_array().iter()).all(|v| v.abs() < 1e-4 || (v.abs() - 1.0).abs() < 1e-4);
        let half = (m * (Vec3::from(self.scale) * 0.5)).abs();
        let c = Vec3::from(self.pos);
        square.then_some((c - half, c + half))
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct GpuLight {
    pub pos_radius: [f32; 4],
    pub color: [f32; 4],
}

pub const MAX_LIGHTS: usize = 64;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Globals {
    pub view_proj: [[f32; 4]; 4],
    pub cam_pos: [f32; 4],
    pub fog: [f32; 4],
    pub ambient_top: [f32; 4],
    pub ambient_bottom: [f32; 4],
    /// The Seeker's Lens: x = the group sought (0 off, 1 department, 2 category,
    /// 3 series), y = which one.
    pub lens: [f32; 4],
    /// Kindred Glow on the runs of carried series: x = reach in metres, y =
    /// strength, z = glint (0 or 1).
    pub glow: [f32; 4],
    pub lights: [GpuLight; MAX_LIGHTS],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct PostParams {
    pub exposure: f32,
    pub bloom: f32,
    pub time: f32,
    pub vignette: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, PartialEq)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
}

const MSAA: u32 = 4;
const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const BLOOM_LEVELS: usize = 6;

/// Instances (boxes, or glyphs), or a model's vertices or indices, in a buffer that
/// grows to fit.
struct GrowBuf<T = Inst> {
    buf: wgpu::Buffer,
    cap: usize,
    len: u32,
    label: &'static str,
    usage: wgpu::BufferUsages,
    of: PhantomData<T>,
}

impl<T: Pod> GrowBuf<T> {
    fn new(device: &wgpu::Device, label: &'static str, cap: usize) -> Self {
        Self::with(device, label, cap, wgpu::BufferUsages::VERTEX)
    }

    /// For indices rather than vertices.
    fn index(device: &wgpu::Device, label: &'static str, cap: usize) -> Self {
        Self::with(device, label, cap, wgpu::BufferUsages::INDEX)
    }

    fn with(device: &wgpu::Device, label: &'static str, cap: usize, usage: wgpu::BufferUsages) -> Self {
        let buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: (cap * std::mem::size_of::<T>()) as u64,
            usage: usage | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            buf,
            cap,
            len: 0,
            label,
            usage,
            of: PhantomData,
        }
    }

    fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, data: &[T]) {
        if data.len() > self.cap {
            *self = Self::with(device, self.label, data.len().next_power_of_two(), self.usage);
        }
        if !data.is_empty() {
            queue.write_buffer(&self.buf, 0, bytemuck::cast_slice(data));
        }
        self.len = data.len() as u32;
    }
}

/// GPU timestamps around the scene pass and the whole frame (when the adapter has them).
struct Timer {
    set: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    read: wgpu::Buffer,
    period: f32,
}

/// A scene chunk's instances on the GPU, and its bounds for culling.
struct ChunkGpu {
    opaque: GrowBuf,
    trans: GrowBuf,
    min: Vec3,
    max: Vec3,
}

/// The books in hand modelled in the round (`books::model`): the frame's vertices and
/// indices, and each book's run of indices.
#[derive(Default)]
struct HeldModels {
    verts: Vec<books::ModelVertex>,
    idx: Vec<u32>,
    runs: Vec<std::ops::Range<u32>>,
}

/// What the book shader reads besides its instances (`book_pipe`'s group 1): the glyph
/// atlas, the library's book table (`books::table`) and the binding materials.
struct BookData {
    layout: wgpu::BindGroupLayout,
    atlas: wgpu::TextureView,
    glyph_sampler: wgpu::Sampler,
    materials: wgpu::TextureView,
    sampler: wgpu::Sampler,
    table: wgpu::Buffer,
    /// The table's words, which the models of books in hand are read from too.
    words: Vec<u32>,
    bg: wgpu::BindGroup,
}

impl BookData {
    fn new(
        device: &wgpu::Device,
        layout: wgpu::BindGroupLayout,
        (atlas, glyph_sampler): (wgpu::TextureView, wgpu::Sampler),
        (materials, sampler): (wgpu::TextureView, wgpu::Sampler),
    ) -> Self {
        // Empty until the library's table arrives: no lettering, plain bindings.
        let table = Self::table_buffer(device, 64);
        let bg = Self::group(device, &layout, &atlas, &glyph_sampler, &materials, &sampler, &table);
        Self {
            layout,
            atlas,
            glyph_sampler,
            materials,
            sampler,
            table,
            words: Vec::new(),
            bg,
        }
    }

    /// How many raised bands a book (its instance) has.
    fn bands(&self, inst: &Inst) -> u32 {
        let record = |w: usize| self.words.get(w).copied().unwrap_or(0) as usize;
        let at = record(2) + inst.color[3] as usize * books::RECORD;
        (record(at) as u32 >> 3) & 7
    }

    fn table_buffer(device: &wgpu::Device, words: usize) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("book table"),
            size: (words * 4) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    fn group(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        atlas: &wgpu::TextureView,
        glyph_sampler: &wgpu::Sampler,
        materials: &wgpu::TextureView,
        sampler: &wgpu::Sampler,
        table: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("books"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(atlas),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(glyph_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: table.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(materials),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, words: &[u32]) {
        if words.len() * 4 > self.table.size() as usize {
            self.table = Self::table_buffer(device, words.len().next_power_of_two());
            self.bg = Self::group(
                device,
                &self.layout,
                &self.atlas,
                &self.glyph_sampler,
                &self.materials,
                &self.sampler,
                &self.table,
            );
        }
        queue.write_buffer(&self.table, 0, bytemuck::cast_slice(words));
        self.words = words.to_vec();
    }
}

/// The planes of a view frustum (inside where `dot(xyz, p) + w >= 0`).
pub fn frustum(view_proj: Mat4) -> [Vec4; 6] {
    let r = |i| view_proj.row(i);
    [r(3) + r(0), r(3) - r(0), r(3) + r(1), r(3) - r(1), r(2), r(3) - r(2)]
}

/// Draw a buffer of box instances with the bound pipeline (the box mesh bound too).
fn draw_boxes(rp: &mut wgpu::RenderPass, b: &GrowBuf) {
    if b.len > 0 {
        rp.set_vertex_buffer(1, b.buf.slice(..));
        rp.draw_indexed(0..36, 0, 0..b.len);
    }
}

/// Whether a ball reaching `r` from `c` may be in view.
pub fn ball_visible(planes: &[Vec4; 6], c: Vec3, r: f32) -> bool {
    // Rows aren't normalised: a plane's distance is in units of its normal's length.
    planes
        .iter()
        .all(|p| p.truncate().dot(c) + p.w >= -r * p.truncate().length())
}

fn box_visible(planes: &[Vec4; 6], min: Vec3, max: Vec3) -> bool {
    planes.iter().all(|p| {
        // The corner furthest along the plane's normal.
        let far = Vec3::select(p.truncate().cmpge(Vec3::ZERO), max, min);
        p.truncate().dot(far) + p.w >= 0.0
    })
}

struct Targets {
    msaa_color: wgpu::TextureView,
    depth: wgpu::TextureView,
    resolved: wgpu::TextureView,
    bloom: Vec<wgpu::TextureView>,
    /// bind groups sampling: [resolved, bloom0, bloom1, ...]
    chain_bgs: Vec<wgpu::BindGroup>,
    tonemap_bg: wgpu::BindGroup,
    /// The depth target, for translucent things to read.
    depth_bg: wgpu::BindGroup,
}

pub struct Renderer {
    pub window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub config: wgpu::SurfaceConfiguration,
    scene_pipe: wgpu::RenderPipeline,
    /// Books, drawn with a fragment shader of their own (`fs_book`); books in hand are
    /// modelled in the round (`books::model`) and drawn with `model_pipe`.
    book_pipe: wgpu::RenderPipeline,
    model_pipe: wgpu::RenderPipeline,
    book_data: BookData,
    trans_pipe: wgpu::RenderPipeline,
    beam_pipe: wgpu::RenderPipeline,
    glass_pipe: wgpu::RenderPipeline,
    fx_pipe: wgpu::RenderPipeline,
    fret_pipe: wgpu::RenderPipeline,
    sky_pipe: wgpu::RenderPipeline,
    /// Lettering on signs and labels, and the glyph atlas it is cut from.
    text_pipe: wgpu::RenderPipeline,
    text_bg: wgpu::BindGroup,
    down_first_pipe: wgpu::RenderPipeline,
    down_pipe: wgpu::RenderPipeline,
    up_pipe: wgpu::RenderPipeline,
    tonemap_pipe: wgpu::RenderPipeline,
    chain_layout: wgpu::BindGroupLayout,
    tonemap_layout: wgpu::BindGroupLayout,
    depth_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    globals_buf: wgpu::Buffer,
    globals_bg: wgpu::BindGroup,
    post_buf: wgpu::Buffer,
    /// Every mesh instances are drawn as (the box among them).
    meshes: mesh::Meshes,
    static_batch: mesh::Batch,
    /// Fretwork, fixed and moving, drawn apart from the rest (see `fret_pipe`).
    static_fret: mesh::Batch,
    dyn_fret: mesh::Batch,
    /// Skylights (`kind::GLASS` param 1), drawn with `sky_pipe`, laid down and per
    /// frame.
    static_sky: mesh::Batch,
    dyn_sky: mesh::Batch,
    text_buf: GrowBuf<Glyph>,
    dyn_batch: mesh::Batch,
    /// Books on the move, drawn apart from the other dynamic things (see `book_pipe`).
    dyn_books_buf: GrowBuf,
    trans_batch: mesh::Batch,
    /// Clear glass, drawn apart from the other translucent things (see `glass_pipe`).
    glass_batch: mesh::Batch,
    /// Flames and mist (see `fx_pipe`).
    fx_batch: mesh::Batch,
    /// Moonbeams, drawn apart from the other translucent things (see `beam_pipe`).
    beam_buf: GrowBuf,
    /// The lists the frame's instances are sorted into: dynamic books and the rest,
    /// moonbeams and the other translucent things.
    split: [Vec<Inst>; 4],
    held_buf: GrowBuf,
    models: HeldModels,
    model_verts: GrowBuf<books::ModelVertex>,
    model_idx: GrowBuf<u32>,
    chunks: Vec<ChunkGpu>,
    timer: Option<Timer>,
    targets: Targets,
    pub egui: egui_wgpu::Renderer,
    /// When set, the next frame is also written to this PNG path; `render` returns
    /// how that went.
    pub capture: Option<std::path::PathBuf>,
    /// Every frame is copied out (as RGBA rows) into `recorded`, for a clip.
    pub record: bool,
    pub recorded: Option<Vec<u8>>,
    can_capture: bool,
    /// Diagnostics: time blocked acquiring the swapchain image, and when `sync_gpu`, GPU
    /// time for the frame and for its scene pass (from timestamps where the adapter
    /// has them, else the wait for the frame to finish).
    pub acquire_ms: f32,
    pub gpu_ms: f32,
    pub gpu_scene_ms: f32,
    pub sync_gpu: bool,
    /// Scene chunks drawn, and uploaded, last frame.
    pub drawn_chunks: usize,
    pub uploaded_chunks: usize,
}

pub struct FrameInput<'a> {
    pub globals: &'a Globals,
    pub post: PostParams,
    pub dynamic: &'a [Inst],
    pub trans: &'a [Inst],
    pub held: &'a [Inst],
    pub clear: [f32; 3],
    pub egui_prims: &'a [egui::ClippedPrimitive],
    pub egui_textures: &'a egui::TexturesDelta,
    pub pixels_per_point: f32,
}

impl Renderer {
    pub fn new(window: Arc<Window>) -> Self {
        let size = window.inner_size();
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY | wgpu::Backends::GL,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let surface = instance.create_surface(window.clone()).expect("create surface");
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .expect("no adapter");
        eprintln!("hushfold: using {:?}", adapter.get_info().name);
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("hushfold"),
            required_features: adapter.features() & wgpu::Features::TIMESTAMP_QUERY,
            required_limits: wgpu::Limits::default(),
            ..Default::default()
        }))
        .expect("request device");

        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| matches!(f, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm))
            .unwrap_or(caps.formats[0]);
        let present_mode = match std::env::var("HUSHFOLD_PRESENT").as_deref() {
            Ok("immediate") if caps.present_modes.contains(&wgpu::PresentMode::Immediate) => {
                wgpu::PresentMode::Immediate
            }
            Ok("fifo") => wgpu::PresentMode::Fifo,
            _ if caps.present_modes.contains(&wgpu::PresentMode::Mailbox) => wgpu::PresentMode::Mailbox,
            _ => wgpu::PresentMode::Fifo,
        };
        eprintln!(
            "hushfold: present mode {present_mode:?} (available {:?})",
            caps.present_modes
        );
        let can_capture = caps.usages.contains(wgpu::TextureUsages::COPY_SRC);
        let mut usage = wgpu::TextureUsages::RENDER_ATTACHMENT;
        if can_capture {
            usage |= wgpu::TextureUsages::COPY_SRC;
        }
        let config = wgpu::SurfaceConfiguration {
            usage,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode,
            desired_maximum_frame_latency: 2,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
        };
        surface.configure(&device, &config);

        // ---- scene pipelines
        let scene_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("scene"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("globals"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let globals_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let globals_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("globals"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals_buf.as_entire_binding(),
            }],
        });
        let scene_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("scene"),
            bind_group_layouts: &[Some(&globals_layout)],
            immediate_size: 0,
        });
        // Translucent things also read the opaque scene's depth: moonbeams are lit only as
        // far as the eye can see into them.
        let depth_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("scene depth"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Depth,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: true,
                },
                count: None,
            }],
        });
        let trans_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("trans"),
            bind_group_layouts: &[Some(&globals_layout), Some(&depth_layout)],
            immediate_size: 0,
        });
        let vb_layouts = [
            wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Vertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3],
            },
            wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Inst>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &wgpu::vertex_attr_array![
                    2 => Float32x3, 3 => Uint32, 4 => Float32x4, 5 => Float32x3, 6 => Uint32, 7 => Float32x4, 9 => Uint32, 10 => Float32x3
                ],
            },
        ];
        // `cut`: holes cut out of it (`fs_fret`), its edges smoothed by the samples covered.
        let make_scene = |label: &str,
                          layout: &wgpu::PipelineLayout,
                          (vs, buffers): (&str, &[wgpu::VertexBufferLayout]),
                          fs: &str,
                          blend: Option<wgpu::BlendState>,
                          (write, compare): (bool, wgpu::CompareFunction),
                          (cull, cut): (bool, bool)| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module: &scene_shader,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers,
                },
                primitive: wgpu::PrimitiveState {
                    cull_mode: if cull { Some(wgpu::Face::Back) } else { None },
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(write),
                    depth_compare: Some(compare),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState {
                    count: MSAA,
                    alpha_to_coverage_enabled: cut,
                    ..Default::default()
                },
                fragment: Some(wgpu::FragmentState {
                    module: &scene_shader,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: HDR,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        use wgpu::CompareFunction::{Always, Less};
        let boxes = ("vs_main", &vb_layouts[..]);
        let solid = (true, false);
        let both_sides = (false, false);
        let scene_pipe = make_scene("scene", &scene_layout, boxes, "fs_main", None, (true, Less), solid);
        let trans_pipe = make_scene(
            "trans",
            &trans_layout,
            boxes,
            "fs_trans",
            Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            (false, Less),
            both_sides,
        );
        // Moonbeams test the depth themselves (`fs_beam`): standing in one, the haze
        // between the eye and a wall must stay where the shaft's far side is behind it.
        let beam_pipe = make_scene(
            "beams",
            &trans_layout,
            boxes,
            "fs_beam",
            Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            (false, Always),
            both_sides,
        );
        let glass_pipe = make_scene(
            "glass",
            &trans_layout,
            boxes,
            "fs_glass",
            Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            (false, Less),
            both_sides,
        );
        // Flames and mist are volumes the eye looks through, so they too test the depth
        // themselves (`fs_fx`), as the moonbeams do.
        let fx_pipe = make_scene(
            "flames and mist",
            &trans_layout,
            boxes,
            "fs_fx",
            Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            (false, Always),
            both_sides,
        );
        // Fretwork's holes are cut out (`fs_fret` discards), which costs a pipeline its
        // early depth test: apart, the rest of the scene keeps it.
        let fret_pipe = make_scene(
            "fretwork",
            &scene_layout,
            boxes,
            "fs_fret",
            None,
            (true, Less),
            (true, true),
        );
        let sky_pipe = make_scene("sky", &scene_layout, boxes, "fs_sky", None, (true, Less), solid);

        // Fragment shaders' textures and samplers.
        let tex_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let samp_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        };

        // ---- lettering: glyph quads cut from a distance-field atlas, over the surfaces
        // they are set on (so drawn after them, testing depth but not writing it).
        let (aw, ah, levels) = text::atlas();
        let atlas = device.create_texture_with_data(
            &queue,
            &wgpu::TextureDescriptor {
                label: Some("glyphs"),
                size: wgpu::Extent3d {
                    width: aw,
                    height: ah,
                    depth_or_array_layers: 1,
                },
                mip_level_count: text::LEVELS,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::R8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::MipMajor,
            &levels.concat(),
        );
        let glyph_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("glyphs"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            anisotropy_clamp: 8,
            ..Default::default()
        });
        let text_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("glyphs"),
            entries: &[tex_entry(1), samp_entry(2)],
        });
        let atlas_view = atlas.create_view(&Default::default());
        let text_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("glyphs"),
            layout: &text_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&atlas_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&glyph_sampler),
                },
            ],
        });
        let text_pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("lettering"),
            layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("lettering"),
                bind_group_layouts: &[Some(&globals_layout), Some(&text_layout)],
                immediate_size: 0,
            })),
            vertex: wgpu::VertexState {
                module: &scene_shader,
                entry_point: Some("vs_text"),
                compilation_options: Default::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Glyph>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x3, 1 => Uint32, 2 => Float32x3, 3 => Float32x3, 4 => Float32x4, 5 => Float32x4
                    ],
                }],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: Default::default(),
                // Toward the eye, so the board under the letters never shows through.
                bias: wgpu::DepthBiasState {
                    constant: -4,
                    slope_scale: -1.0,
                    clamp: 0.0,
                },
            }),
            multisample: wgpu::MultisampleState {
                count: MSAA,
                ..Default::default()
            },
            fragment: Some(wgpu::FragmentState {
                module: &scene_shader,
                entry_point: Some("fs_text"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: HDR,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });

        // ---- books: a pipeline of their own (`fs_book`), which also reads the glyph
        // atlas, the library's book table and a texture of binding materials.
        let (tex_size, tex_levels) = books::material();
        let materials = device.create_texture_with_data(
            &queue,
            &wgpu::TextureDescriptor {
                label: Some("book materials"),
                size: wgpu::Extent3d {
                    width: tex_size,
                    height: tex_size,
                    depth_or_array_layers: 1,
                },
                mip_level_count: tex_levels.len() as u32,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::MipMajor,
            &tex_levels.concat(),
        );
        let book_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("books"),
            entries: &[
                tex_entry(1),
                samp_entry(2),
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                tex_entry(4),
                samp_entry(5),
            ],
        });
        let book_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("books"),
            bind_group_layouts: &[Some(&globals_layout), Some(&book_layout)],
            immediate_size: 0,
        });
        let book_pipe = make_scene("books", &book_pl, boxes, "fs_book", None, (true, Less), solid);
        let model_layouts = [
            wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<books::ModelVertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 8 => Float32x3],
            },
            vb_layouts[1].clone(),
        ];
        let model_pipe = make_scene(
            "book models",
            &book_pl,
            ("vs_book_model", &model_layouts),
            "fs_book",
            None,
            (true, Less),
            solid,
        );
        let book_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("book materials"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            anisotropy_clamp: 8,
            ..Default::default()
        });
        let book_data = BookData::new(
            &device,
            book_layout,
            (atlas_view, glyph_sampler),
            (materials.create_view(&Default::default()), book_sampler),
        );

        // ---- post pipelines
        let post_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("post"),
            source: wgpu::ShaderSource::Wgsl(include_str!("post.wgsl").into()),
        });
        let chain_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("chain"),
            entries: &[tex_entry(0), samp_entry(1)],
        });
        let tonemap_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("tonemap"),
            entries: &[
                tex_entry(0),
                samp_entry(1),
                tex_entry(2),
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let chain_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("chain"),
            bind_group_layouts: &[Some(&chain_layout)],
            immediate_size: 0,
        });
        let tonemap_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("tonemap"),
            bind_group_layouts: &[Some(&tonemap_layout)],
            immediate_size: 0,
        });
        let make_post = |label: &str, layout: &wgpu::PipelineLayout, fs: &str, format, blend| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module: &post_shader,
                    entry_point: Some("vs_full"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &post_shader,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let additive = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent::OVER,
        };
        let down_first_pipe = make_post("down_first", &chain_pl, "fs_down_first", HDR, None);
        let down_pipe = make_post("down", &chain_pl, "fs_down", HDR, None);
        let up_pipe = make_post("up", &chain_pl, "fs_up", HDR, Some(additive));
        let tonemap_pipe = make_post("tonemap", &tonemap_pl, "fs_tonemap", format, None);

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("linear"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let post_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("post"),
            size: std::mem::size_of::<PostParams>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let meshes = mesh::Meshes::new(&device, &queue);

        let targets = Self::make_targets(
            &device,
            &config,
            &chain_layout,
            &tonemap_layout,
            &depth_layout,
            &sampler,
            &post_buf,
        );
        let timer = device.features().contains(wgpu::Features::TIMESTAMP_QUERY).then(|| {
            let buf = |label, usage| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some(label),
                    size: 3 * 8,
                    usage,
                    mapped_at_creation: false,
                })
            };
            use wgpu::BufferUsages as U;
            Timer {
                set: device.create_query_set(&wgpu::QuerySetDescriptor {
                    label: Some("timestamps"),
                    ty: wgpu::QueryType::Timestamp,
                    count: 3,
                }),
                resolve: buf("timestamps", U::QUERY_RESOLVE | U::COPY_SRC),
                read: buf("timestamps read", U::MAP_READ | U::COPY_DST),
                period: queue.get_timestamp_period(),
            }
        });
        let egui = egui_wgpu::Renderer::new(
            &device,
            format,
            egui_wgpu::RendererOptions {
                msaa_samples: 1,
                ..Default::default()
            },
        );

        Self {
            static_batch: mesh::Batch::new(&device, "static", 1024),
            static_fret: mesh::Batch::new(&device, "fretwork", 64),
            dyn_fret: mesh::Batch::new(&device, "moving fretwork", 64),
            static_sky: mesh::Batch::new(&device, "skylights", 16),
            dyn_sky: mesh::Batch::new(&device, "skylights per frame", 4),
            text_buf: GrowBuf::new(&device, "lettering", 1024),
            dyn_batch: mesh::Batch::new(&device, "dynamic", 16384),
            dyn_books_buf: GrowBuf::new(&device, "dynamic books", 1024),
            trans_batch: mesh::Batch::new(&device, "trans", 16384),
            glass_batch: mesh::Batch::new(&device, "glass", 256),
            fx_batch: mesh::Batch::new(&device, "flames and mist", 256),
            beam_buf: GrowBuf::new(&device, "beams", 64),
            split: Default::default(),
            held_buf: GrowBuf::new(&device, "held", 256),
            models: Default::default(),
            model_verts: GrowBuf::new(&device, "held models", 4096),
            model_idx: GrowBuf::index(&device, "held model indices", 16384),
            meshes,
            chunks: Vec::new(),
            timer,
            window,
            surface,
            device,
            queue,
            config,
            scene_pipe,
            book_pipe,
            model_pipe,
            book_data,
            trans_pipe,
            beam_pipe,
            glass_pipe,
            fx_pipe,
            fret_pipe,
            sky_pipe,
            text_pipe,
            text_bg,
            down_first_pipe,
            down_pipe,
            up_pipe,
            tonemap_pipe,
            chain_layout,
            tonemap_layout,
            depth_layout,
            sampler,
            globals_buf,
            globals_bg,
            post_buf,
            targets,
            egui,
            capture: None,
            record: false,
            recorded: None,
            can_capture,
            acquire_ms: 0.0,
            gpu_ms: 0.0,
            gpu_scene_ms: 0.0,
            sync_gpu: false,
            drawn_chunks: 0,
            uploaded_chunks: 0,
        }
    }

    fn make_targets(
        device: &wgpu::Device,
        config: &wgpu::SurfaceConfiguration,
        chain_layout: &wgpu::BindGroupLayout,
        tonemap_layout: &wgpu::BindGroupLayout,
        depth_layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        post_buf: &wgpu::Buffer,
    ) -> Targets {
        let tex = |label, w: u32, h: u32, format, samples, usage| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width: w.max(1),
                        height: h.max(1),
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: samples,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let (w, h) = (config.width, config.height);
        let rt = wgpu::TextureUsages::RENDER_ATTACHMENT;
        let rts = rt | wgpu::TextureUsages::TEXTURE_BINDING;
        let msaa_color = tex("msaa color", w, h, HDR, MSAA, rt);
        let depth = tex("depth", w, h, DEPTH, MSAA, rts);
        let resolved = tex("resolved", w, h, HDR, 1, rts);
        let mut bloom = Vec::new();
        let (mut bw, mut bh) = (w, h);
        for _ in 0..BLOOM_LEVELS {
            bw = (bw / 2).max(1);
            bh = (bh / 2).max(1);
            bloom.push(tex("bloom", bw, bh, HDR, 1, rts));
        }
        let chain_bg = |view: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("chain"),
                layout: chain_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(sampler),
                    },
                ],
            })
        };
        let mut chain_bgs = vec![chain_bg(&resolved)];
        for b in &bloom {
            chain_bgs.push(chain_bg(b));
        }
        let tonemap_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("tonemap"),
            layout: tonemap_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&resolved),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&bloom[0]),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: post_buf.as_entire_binding(),
                },
            ],
        });
        let depth_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scene depth"),
            layout: depth_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&depth),
            }],
        });
        Targets {
            msaa_color,
            depth,
            resolved,
            bloom,
            chain_bgs,
            tonemap_bg,
            depth_bg,
        }
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 {
            return;
        }
        self.config.width = w;
        self.config.height = h;
        self.surface.configure(&self.device, &self.config);
        self.targets = Self::make_targets(
            &self.device,
            &self.config,
            &self.chain_layout,
            &self.tonemap_layout,
            &self.depth_layout,
            &self.sampler,
            &self.post_buf,
        );
    }

    pub fn aspect(&self) -> f32 {
        self.config.width as f32 / self.config.height.max(1) as f32
    }

    /// The size of the frames drawn.
    pub fn size(&self) -> (u32, u32) {
        (self.config.width, self.config.height)
    }

    /// The frame copied into `buf` (rows `row` bytes apart), as RGBA rows.
    fn read_capture(&self, buf: &wgpu::Buffer, row: u32) -> Vec<u8> {
        let (w, h) = (self.config.width, self.config.height);
        buf.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        let _ = self.device.poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        });
        let data = buf.slice(..).get_mapped_range();
        let bgra = matches!(
            self.config.format,
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        );
        let mut pixels = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            let line = &data[(y * row) as usize..(y * row + w * 4) as usize];
            for px in line.as_chunks::<4>().0 {
                if bgra {
                    pixels.extend_from_slice(&[px[2], px[1], px[0], 255]);
                } else {
                    pixels.extend_from_slice(&[px[0], px[1], px[2], 255]);
                }
            }
        }
        pixels
    }

    fn save_capture(&self, path: &std::path::Path, pixels: &[u8]) -> Result<(), String> {
        let (w, h) = (self.config.width, self.config.height);
        let result = std::fs::File::create(path).map_err(|e| e.to_string()).and_then(|f| {
            let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w, h);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            let mut wr = enc.write_header().map_err(|e| e.to_string())?;
            wr.write_image_data(pixels).map_err(|e| e.to_string())
        });
        match &result {
            Ok(()) => eprintln!("hushfold: saved {}", path.display()),
            Err(e) => eprintln!("hushfold: screenshot failed: {e}"),
        }
        result
    }

    /// The library's fixed instances, and its own meshes (`mesh::LIBRARY` on).
    pub fn set_static(&mut self, insts: &[Inst], meshes: &[mesh::Mesh]) {
        self.meshes.set_library(&self.device, &self.queue, meshes);
        let fret = |i: &&Inst| i.kind == kind::FRET;
        self.static_batch
            .upload(&self.device, &self.queue, insts.iter().filter(|i| !fret(i) && !sky(i)));
        self.static_fret
            .upload(&self.device, &self.queue, insts.iter().filter(fret));
        self.static_sky
            .upload(&self.device, &self.queue, insts.iter().filter(|i| sky(i)));
    }

    /// The library's lettering.
    pub fn set_text(&mut self, glyphs: &[Glyph]) {
        self.text_buf.upload(&self.device, &self.queue, glyphs);
    }

    /// The library's book table (`books::table`), which every book is drawn from.
    pub fn set_books(&mut self, series: &[crate::catalog::Series]) {
        self.book_data.upload(&self.device, &self.queue, &books::table(series));
    }

    /// Upload the scene chunks that have changed (and forget any beyond them).
    pub fn sync_chunks(&mut self, chunks: &mut [crate::scene::Chunk]) {
        self.chunks.truncate(chunks.len());
        while self.chunks.len() < chunks.len() {
            self.chunks.push(ChunkGpu {
                opaque: GrowBuf::new(&self.device, "chunk", 64),
                trans: GrowBuf::new(&self.device, "chunk ghosts", 64),
                min: Vec3::ZERO,
                max: Vec3::ZERO,
            });
        }
        self.uploaded_chunks = 0;
        for (g, c) in self.chunks.iter_mut().zip(chunks.iter_mut()) {
            if c.upload {
                self.uploaded_chunks += 1;
                g.opaque.upload(&self.device, &self.queue, &c.opaque);
                g.trans.upload(&self.device, &self.queue, &c.trans);
                (g.min, g.max) = (c.min, c.max);
                c.upload = false;
            }
        }
    }

    /// Drop every chunk (a different library is coming).
    pub fn clear_chunks(&mut self) {
        self.chunks.clear();
    }

    /// Draw a frame; if it was captured (see `capture`), where to, or why not.
    pub fn render(&mut self, f: FrameInput) -> Option<Result<std::path::PathBuf, String>> {
        let t_acquire = std::time::Instant::now();
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                return None;
            }
            _ => return None,
        };
        self.acquire_ms = t_acquire.elapsed().as_secs_f32() * 1000.0;
        let view = frame.texture.create_view(&Default::default());

        self.queue
            .write_buffer(&self.globals_buf, 0, bytemuck::bytes_of(f.globals));
        self.queue.write_buffer(&self.post_buf, 0, bytemuck::bytes_of(&f.post));
        let [books, others, beams, rest] = &mut self.split;
        let sort = |from: &[Inst], k: u32, yes: &mut Vec<Inst>, no: &mut Vec<Inst>| {
            yes.clear();
            no.clear();
            for inst in from {
                if inst.kind == k {
                    yes.push(*inst);
                } else {
                    no.push(*inst);
                }
            }
        };
        sort(f.dynamic, kind::BOOK, books, others);
        sort(f.trans, kind::SHAFT, beams, rest);
        self.dyn_books_buf.upload(&self.device, &self.queue, books);
        let fret = |i: &&Inst| i.kind == kind::FRET;
        self.dyn_batch
            .upload(&self.device, &self.queue, others.iter().filter(|i| !fret(i) && !sky(i)));
        self.dyn_sky
            .upload(&self.device, &self.queue, others.iter().filter(|i| sky(i)));
        self.dyn_fret
            .upload(&self.device, &self.queue, others.iter().filter(fret));
        let clear = |i: &&Inst| i.kind == kind::CLEAR;
        let fx = |i: &&Inst| matches!(i.kind, kind::FIRE | kind::MIST);
        self.trans_batch
            .upload(&self.device, &self.queue, rest.iter().filter(|i| !clear(i) && !fx(i)));
        self.glass_batch
            .upload(&self.device, &self.queue, rest.iter().filter(clear));
        self.fx_batch.upload(&self.device, &self.queue, rest.iter().filter(fx));
        self.beam_buf.upload(&self.device, &self.queue, beams);
        self.held_buf.upload(&self.device, &self.queue, f.held);
        let m = &mut self.models;
        m.verts.clear();
        m.idx.clear();
        m.runs.clear();
        for inst in f.held {
            let from = m.idx.len() as u32;
            books::model(
                Vec3::from(inst.scale),
                self.book_data.bands(inst),
                &mut m.verts,
                &mut m.idx,
            );
            m.runs.push(from..m.idx.len() as u32);
        }
        self.model_verts.upload(&self.device, &self.queue, &m.verts);
        self.model_idx.upload(&self.device, &self.queue, &m.idx);

        // Chunks in view, nearest first (so near books hide far ones early).
        let planes = frustum(Mat4::from_cols_array_2d(&f.globals.view_proj));
        let eye = Vec3::from_slice(&f.globals.cam_pos[..3]);
        let mut visible: Vec<(f32, usize)> = (self.chunks.iter().enumerate())
            .filter(|(_, c)| (c.opaque.len > 0 || c.trans.len > 0) && box_visible(&planes, c.min, c.max))
            .map(|(i, c)| (((c.min + c.max) * 0.5).distance_squared(eye), i))
            .collect();
        visible.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.drawn_chunks = visible.len();

        let mut enc = self.device.create_command_encoder(&Default::default());
        let t = &self.targets;
        let timer = self.timer.as_ref().filter(|_| self.sync_gpu);
        let stamp = |begin, end| {
            timer.map(|tm| wgpu::RenderPassTimestampWrites {
                query_set: &tm.set,
                beginning_of_pass_write_index: begin,
                end_of_pass_write_index: end,
            })
        };
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scene"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &t.msaa_color,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: f.clear[0] as f64,
                            g: f.clear[1] as f64,
                            b: f.clear[2] as f64,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &t.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: stamp(Some(0), None),
                occlusion_query_set: None,
                multiview_mask: None,
            });
            rp.set_bind_group(0, &self.globals_bg, &[]);
            self.meshes.bind(&mut rp);
            // Walls and floors first: they hide whole rooms of books behind them. The
            // chunks hold only books.
            rp.set_pipeline(&self.scene_pipe);
            self.meshes.draw(&mut rp, &self.static_batch);
            rp.set_pipeline(&self.book_pipe);
            rp.set_bind_group(1, &self.book_data.bg, &[]);
            for &(_, i) in &visible {
                draw_boxes(&mut rp, &self.chunks[i].opaque);
            }
            draw_boxes(&mut rp, &self.dyn_books_buf);
            rp.set_pipeline(&self.scene_pipe);
            self.meshes.draw(&mut rp, &self.dyn_batch);
            rp.set_pipeline(&self.fret_pipe);
            self.meshes.draw(&mut rp, &self.static_fret);
            self.meshes.draw(&mut rp, &self.dyn_fret);
            rp.set_pipeline(&self.sky_pipe);
            self.meshes.draw(&mut rp, &self.static_sky);
            self.meshes.draw(&mut rp, &self.dyn_sky);
            if self.text_buf.len > 0 {
                rp.set_pipeline(&self.text_pipe);
                rp.set_bind_group(1, &self.text_bg, &[]);
                rp.set_vertex_buffer(0, self.text_buf.buf.slice(..));
                rp.draw(0..4, 0..self.text_buf.len);
            }
        }
        {
            // Translucent things in a pass of their own, with the depth read-only, so they
            // can also read it.
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("trans"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &t.msaa_color,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &t.depth,
                    depth_ops: None,
                    stencil_ops: None,
                }),
                timestamp_writes: stamp(None, Some(1)),
                occlusion_query_set: None,
                multiview_mask: None,
            });
            rp.set_bind_group(0, &self.globals_bg, &[]);
            rp.set_bind_group(1, &t.depth_bg, &[]);
            self.meshes.bind(&mut rp);
            rp.set_pipeline(&self.trans_pipe);
            for &(_, i) in visible.iter().rev() {
                draw_boxes(&mut rp, &self.chunks[i].trans);
            }
            self.meshes.draw(&mut rp, &self.trans_batch);
            // Before the glass, which may stand in front of them (a jar's cloud, a
            // lamp's flame in its chimney).
            rp.set_pipeline(&self.fx_pipe);
            self.meshes.draw(&mut rp, &self.fx_batch);
            rp.set_pipeline(&self.glass_pipe);
            self.meshes.draw(&mut rp, &self.glass_batch);
            if self.beam_buf.len > 0 {
                rp.set_pipeline(&self.beam_pipe);
                draw_boxes(&mut rp, &self.beam_buf);
            }
        }
        {
            // Held books: cleared depth so they never clip into shelves; resolves MSAA.
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("held"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &t.msaa_color,
                    depth_slice: None,
                    resolve_target: Some(&t.resolved),
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Discard,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &t.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if self.held_buf.len > 0 {
                rp.set_bind_group(0, &self.globals_bg, &[]);
                rp.set_bind_group(1, &self.book_data.bg, &[]);
                rp.set_pipeline(&self.model_pipe);
                rp.set_vertex_buffer(0, self.model_verts.buf.slice(..));
                rp.set_vertex_buffer(1, self.held_buf.buf.slice(..));
                rp.set_index_buffer(self.model_idx.buf.slice(..), wgpu::IndexFormat::Uint32);
                for (i, run) in self.models.runs.iter().enumerate() {
                    rp.draw_indexed(run.clone(), 0, i as u32..i as u32 + 1);
                }
            }
        }
        // Bloom: downsample chain then additive upsample back to level 0.
        let simple_pass = |enc: &mut wgpu::CommandEncoder,
                           target: &wgpu::TextureView,
                           pipe: &wgpu::RenderPipeline,
                           bg: &wgpu::BindGroup,
                           load: wgpu::LoadOp<wgpu::Color>| {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("post"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            rp.set_pipeline(pipe);
            rp.set_bind_group(0, bg, &[]);
            rp.draw(0..3, 0..1);
        };
        let clear = wgpu::LoadOp::Clear(wgpu::Color::BLACK);
        for lvl in 0..BLOOM_LEVELS {
            let pipe = if lvl == 0 {
                &self.down_first_pipe
            } else {
                &self.down_pipe
            };
            simple_pass(&mut enc, &t.bloom[lvl], pipe, &t.chain_bgs[lvl], clear);
        }
        for lvl in (1..BLOOM_LEVELS).rev() {
            simple_pass(
                &mut enc,
                &t.bloom[lvl - 1],
                &self.up_pipe,
                &t.chain_bgs[lvl + 1],
                wgpu::LoadOp::Load,
            );
        }
        simple_pass(&mut enc, &view, &self.tonemap_pipe, &t.tonemap_bg, clear);

        // egui
        let sd = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [self.config.width, self.config.height],
            pixels_per_point: f.pixels_per_point,
        };
        for (id, delta) in &f.egui_textures.set {
            self.egui.update_texture(&self.device, &self.queue, *id, delta);
        }
        let extra = self
            .egui
            .update_buffers(&self.device, &self.queue, &mut enc, f.egui_prims, &sd);
        {
            let rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("egui"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: stamp(None, Some(2)),
                occlusion_query_set: None,
                multiview_mask: None,
            });
            let mut rp = rp.forget_lifetime();
            self.egui.render(&mut rp, f.egui_prims, &sd);
        }
        for id in &f.egui_textures.free {
            self.egui.free_texture(id);
        }
        let mut captured = None;
        let capture = self.capture.take().filter(|_| {
            if !self.can_capture {
                eprintln!("hushfold: screenshot failed: the surface can't be copied from");
                captured = Some(Err("this display doesn't allow it".to_string()));
            }
            self.can_capture
        });
        let copy = capture.is_some() || (self.record && self.can_capture);
        let readback = copy.then(|| {
            let (w, h) = (self.config.width, self.config.height);
            let row = (w * 4).div_ceil(256) * 256;
            let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("capture"),
                size: (row * h) as u64,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            enc.copy_texture_to_buffer(
                frame.texture.as_image_copy(),
                wgpu::TexelCopyBufferInfo {
                    buffer: &buf,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(row),
                        rows_per_image: None,
                    },
                },
                wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
            );
            (buf, row)
        });
        if let Some(tm) = timer {
            enc.resolve_query_set(&tm.set, 0..3, &tm.resolve, 0);
            enc.copy_buffer_to_buffer(&tm.resolve, 0, &tm.read, 0, 3 * 8);
        }
        let t_gpu = std::time::Instant::now();
        self.queue
            .submit(extra.into_iter().chain(std::iter::once(enc.finish())));
        if self.sync_gpu {
            if let Some(tm) = &self.timer {
                tm.read.slice(..).map_async(wgpu::MapMode::Read, |_| {});
            }
            let _ = self.device.poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            });
            self.gpu_ms = t_gpu.elapsed().as_secs_f32() * 1000.0;
            if let Some(tm) = &self.timer {
                let ticks: Vec<u64> = {
                    let data = tm.read.slice(..).get_mapped_range();
                    bytemuck::cast_slice::<u8, u64>(&data).to_vec()
                };
                tm.read.unmap();
                let ms = |a: u64, b: u64| b.saturating_sub(a) as f32 * tm.period / 1e6;
                self.gpu_ms = ms(ticks[0], ticks[2]);
                self.gpu_scene_ms = ms(ticks[0], ticks[1]);
            }
        }
        if let Some((buf, row)) = readback {
            let pixels = self.read_capture(&buf, row);
            if let Some(path) = capture {
                captured = Some(self.save_capture(&path, &pixels).map(|()| path));
            }
            if self.record {
                self.recorded = Some(pixels);
            }
        }
        self.window.pre_present_notify();
        frame.present();
        captured
    }
}
