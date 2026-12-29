use bevy::audio::{AudioSink, AudioSinkPlayback, PlaybackSettings, Volume};
use bevy::prelude::*;
use bevy::text::FontSize;
use bevy::{asset::RenderAssetUsages, color::ColorToComponents, mesh::PrimitiveTopology};
use bevy::{picking::hover::Hovered, ui::Pressed, ui_widgets::Button};
use mycelium_simulation::{Action, Blight, Kind, NAMES, Organism, SEASONS, Scenario, Simulation};
use std::time::Duration;

mod interface;
const BG: Color = Color::srgb(0.025, 0.045, 0.075);
const PANEL: Color = Color::srgb(0.055, 0.085, 0.13);
const SURFACE: Color = Color::srgb(0.085, 0.13, 0.19);
const BORDER: Color = Color::srgb(0.15, 0.22, 0.30);
const INK: Color = Color::srgb(0.89, 0.93, 0.97);
const MUTED: Color = Color::srgb(0.57, 0.67, 0.76);
const TEAL: Color = Color::srgb(0.25, 0.86, 0.76);
const AMBER: Color = Color::srgb(1.0, 0.70, 0.35);
const VIOLET: Color = Color::srgb(0.78, 0.61, 1.0);
const SEASON_TICK: Duration = Duration::from_millis(50);

#[derive(Resource)]
struct Session {
    sim: Simulation,
    paused: bool,
    speed: u32,
    elapsed: Duration,
    selected: Option<u64>,
    overlay: usize,
    scenario: usize,
    notice: String,
    zoom: f32,
    pan: Vec2,
    motion: bool,
    particle_stride: usize,
    autosave: bool,
    slot: u8,
    auto_interval: u64,
    last_auto: u64,
    sound: bool,
    feedback: bool,
    focus: Option<usize>,
    diagnostics: bool,
    tick_ms: f64,
    fps: f64,
    analytics: bool,
    settings: bool,
    views: bool,
    scenario_menu: bool,
    scenario_preview: usize,
    analytics_page: usize,
    link_from: Option<(u64, bool)>,
    replay_source: Option<Vec<u8>>,
}
const OVERLAYS: [&str; 12] = [
    "Ecosystem",
    "Carbon",
    "Nitrogen",
    "Phosphorus",
    "Moisture",
    "Transport",
    "Health",
    "Blight",
    "Quarantine",
    "Connectivity",
    "Resilience",
    "Seasonal stress",
];
#[derive(Component, Clone, Copy)]
enum Field {
    Header,
    Overview,
    Inspector,
    Activity,
    Footer,
    Mode,
    Scenarios,
    Legend,
    Diagnostics,
    Analytics,
    Clock,
    RunState,
    PauseLabel,
    SpeedLabel,
    MotionLabel,
    SoundLabel,
    AutosaveLabel,
    SlotLabel,
    ParticleLabel,
    IntervalLabel,
    ViewCount,
    Health,
    InspectorHealth,
    InspectorStatus,
    InspectorNetwork,
    InspectorTransfer,
    ScenarioPreview,
    LinkHint,
}
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Control {
    Pause,
    Step,
    Speed,
    Overlay,
    Quarantine,
    Reopen,
    Support,
    Save,
    Load,
    Scenario,
    Connect,
    Disconnect,
    Motion,
    Autosave,
    Sound,
    Slot,
    Interval,
    Rewind,
    Forward,
    Analytics,
    AnalyticsNext,
    Particles,
    Settings,
    Views,
    StartScenario,
    Center,
    ClearSelection,
    ResetView,
}
const CONTROL_ORDER: [Control; 28] = [
    Control::Overlay,
    Control::Scenario,
    Control::Quarantine,
    Control::Reopen,
    Control::Support,
    Control::Connect,
    Control::Disconnect,
    Control::Pause,
    Control::Step,
    Control::Speed,
    Control::Save,
    Control::Load,
    Control::Motion,
    Control::Autosave,
    Control::Sound,
    Control::Slot,
    Control::Interval,
    Control::Rewind,
    Control::Forward,
    Control::Analytics,
    Control::AnalyticsNext,
    Control::Particles,
    Control::Settings,
    Control::Views,
    Control::StartScenario,
    Control::Center,
    Control::ClearSelection,
    Control::ResetView,
];
#[derive(Component)]
struct MapCamera;

fn main() {
    if std::env::args().any(|a| a == "--headless") {
        let args: Vec<_> = std::env::args().collect();
        let seed = args.get(2).and_then(|x| x.parse().ok()).unwrap_or(42);
        let ticks = args.get(3).and_then(|x| x.parse().ok()).unwrap_or(1000);
        let pop = args.get(4).and_then(|x| x.parse().ok()).unwrap_or(5000);
        let mut sim = Simulation::new(seed, Scenario::FirstConnections, pop, 1200);
        let start = std::time::Instant::now();
        for _ in 0..ticks {
            sim.step()
        }
        let errors = sim.conservation_errors();
        println!(
            "tick={} hash={:016x} metrics={:?} conservation={:?} elapsed={:?}",
            sim.state().tick,
            sim.state().metrics.hash,
            sim.state().metrics,
            errors,
            start.elapsed()
        );
        return;
    }
    let capture_scenario = std::env::var("MYCELIUM_CAPTURE_SCENARIO")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|&i| i < Scenario::ALL.len())
        .unwrap_or(0);
    let capture_selected = std::env::var("MYCELIUM_CAPTURE_SELECTION")
        .ok()
        .and_then(|v| v.parse::<u64>().ok());
    let capture_analytics = std::env::var_os("MYCELIUM_CAPTURE_ANALYTICS").is_some();
    let capture_overlay = std::env::var("MYCELIUM_CAPTURE_OVERLAY")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|&v| v < OVERLAYS.len())
        .unwrap_or(0);
    let capture_panel = if std::env::var_os("MYCELIUM_CAPTURE").is_some() {
        std::env::var("MYCELIUM_CAPTURE_PANEL").unwrap_or_default()
    } else {
        String::new()
    };
    let capture_page = std::env::var("MYCELIUM_CAPTURE_PAGE")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|&v| v < 4)
        .unwrap_or(0);
    App::new()
        .insert_resource(ClearColor(BG))
        .init_resource::<RenderSnapshot>()
        .insert_resource(Bindings::load())
        .insert_resource(Session {
            sim: Simulation::new(42, Scenario::ALL[capture_scenario], 5000, 1200),
            paused: false,
            speed: 1,
            elapsed: Duration::ZERO,
            selected: capture_selected,
            overlay: capture_overlay,
            scenario: capture_scenario,
            notice: "Select an organism in the viewport".into(),
            zoom: 1.,
            pan: Vec2::ZERO,
            motion: true,
            particle_stride: 20,
            autosave: false,
            slot: 1,
            auto_interval: 1200,
            last_auto: 0,
            sound: false,
            feedback: false,
            focus: None,
            diagnostics: false,
            tick_ms: 0.,
            fps: 0.,
            analytics: capture_analytics,
            settings: capture_panel == "settings",
            views: capture_panel == "views",
            scenario_menu: capture_panel == "scenarios",
            scenario_preview: capture_scenario,
            analytics_page: capture_page,
            link_from: None,
            replay_source: None,
        })
        .add_plugins(
            DefaultPlugins
                .set(bevy::asset::AssetPlugin {
                    file_path: asset_directory(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Mycelium Treaty | Ecological Observatory".into(),
                        resolution: (1440, 900).into(),
                        resize_constraints: bevy::window::WindowResizeConstraints {
                            min_width: 900.,
                            min_height: 600.,
                            ..default()
                        },
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                controls,
                focus_style,
                apply_fonts,
                analytics_visibility,
                interface::update_visibility,
                interface::scroll_panels,
                interface::update_meters,
                update_analytics_bars,
                update_timeline,
                update_history_bars,
                advance_sim,
                update_audio,
                refresh_snapshot,
                draw_map,
                update_fields,
                capture,
            )
                .chain(),
        )
        .run();
}
fn label(
    parent: &mut ChildSpawnerCommands,
    text: &str,
    size: f32,
    color: Color,
    field: Option<Field>,
) {
    let mut e = parent.spawn((
        Text::new(text),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    ));
    if let Some(f) = field {
        e.insert(f);
    }
}
#[derive(Component)]
struct NetworkMesh;
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    commands.spawn((
        NetworkMesh,
        Mesh2d(meshes.add(Rectangle::new(1., 1.))),
        MeshMaterial2d(materials.add(ColorMaterial::default())),
    ));
    if std::env::var_os("MYCELIUM_CAPTURE").is_some() {
        use bevy::camera::RenderTarget;
        use bevy::render::render_resource::TextureFormat;
        let image = images.add(Image::new_target_texture(
            1440,
            900,
            TextureFormat::Bgra8UnormSrgb,
            None,
        ));
        commands.insert_resource(CaptureTarget(image.clone()));
        commands.spawn((
            Camera2d,
            MapCamera,
            bevy::ui::IsDefaultUiCamera,
            RenderTarget::Image(image.into()),
        ));
    } else {
        commands.spawn((Camera2d, MapCamera));
    }
    interface::setup_ui(&mut commands);
}
fn perform(s: &mut Session, c: Control) {
    match c {
        Control::ResetView => {
            s.pan = Vec2::ZERO;
            s.zoom = 1.;
            s.notice = "Map view reset".into();
        }
        Control::Center => {
            if let Some(id) = s.selected {
                let data = s.sim.organisms();
                let width = (data.len() as f32).sqrt().ceil();
                if let Some(o) = data.iter().find(|o| o.id == id) {
                    s.pan = map_point(o, width);
                    s.zoom = 0.75;
                    s.notice = "Centered on selected organism".into();
                }
            }
        }
        Control::ClearSelection => {
            s.selected = None;
            s.link_from = None;
            s.notice = "Selection cleared".into();
        }
        Control::Pause => s.paused = !s.paused,
        Control::Step => {
            s.paused = true;
            s.sim.step();
        }
        Control::Speed => {
            s.speed = match s.speed {
                1 => 2,
                2 => 5,
                _ => 1,
            }
        }
        Control::Overlay => s.overlay = (s.overlay + 1) % OVERLAYS.len(),
        Control::Motion => s.motion = !s.motion,
        Control::Particles => {
            s.particle_stride = match s.particle_stride {
                20 => 5,
                5 => 80,
                _ => 20,
            };
            s.notice = format!(
                "Particle intensity {}",
                match s.particle_stride {
                    5 => "high",
                    80 => "low",
                    _ => "medium",
                }
            );
        }
        Control::Analytics => {
            s.analytics = !s.analytics;
            s.settings = false;
            s.views = false;
            s.scenario_menu = false;
        }
        Control::Settings => {
            s.settings = !s.settings;
            s.analytics = false;
            s.views = false;
            s.scenario_menu = false;
        }
        Control::Views => {
            s.views = !s.views;
            s.settings = false;
            s.analytics = false;
            s.scenario_menu = false;
        }
        Control::AnalyticsNext => {
            s.analytics_page = (s.analytics_page + 1) % 4;
        }
        Control::Rewind => {
            let target = s.sim.state().tick.saturating_sub(100);
            if s.replay_source.is_none() {
                s.replay_source = Some(s.sim.save());
            }
            s.sim = s.sim.replay_until(target);
            s.paused = true;
            s.notice = format!("Rewound to tick {target}");
        }
        Control::Forward => {
            if let Some(bytes) = &s.replay_source {
                match Simulation::load(bytes) {
                    Ok(source) => {
                        let target = (s.sim.state().tick + 100).min(source.state().tick);
                        s.sim = source.replay_until(target);
                        s.paused = true;
                        s.notice = format!("Replayed to tick {target}");
                    }
                    Err(e) => s.notice = format!("Replay failed: {e}"),
                }
            } else {
                s.notice = "Rewind first to open the replay timeline".into();
            }
        }
        Control::Slot => {
            s.slot = s.slot % 3 + 1;
            s.notice = format!("Save slot {}", s.slot);
        }
        Control::Interval => {
            s.auto_interval = match s.auto_interval {
                1200 => 2400,
                2400 => 4800,
                _ => 1200,
            };
            s.notice = format!("Autosave every {} ticks", s.auto_interval);
        }
        Control::Sound => {
            s.sound = !s.sound;
            s.notice = format!("Sound {}", if s.sound { "on" } else { "off" });
        }
        Control::Autosave => {
            s.autosave = !s.autosave;
            s.notice = format!("Autosave {}", if s.autosave { "on" } else { "off" });
        }
        Control::Scenario => {
            s.scenario_menu = !s.scenario_menu;
            s.scenario_preview = s.scenario;
            s.settings = false;
            s.analytics = false;
            s.views = false;
        }
        Control::StartScenario => {
            s.scenario = s.scenario_preview;
            s.scenario_menu = false;
            let pop = if Scenario::ALL[s.scenario] == Scenario::DeepRoots {
                10000
            } else {
                5000
            };
            s.sim = Simulation::new(42, Scenario::ALL[s.scenario], pop, 1200);
            s.selected = None;
            s.link_from = None;
            s.replay_source = None;
            s.notice = "New scenario started".into();
            s.pan = Vec2::ZERO;
            s.zoom = 1.;
        }
        Control::Save => {
            let bytes = s.sim.save();
            let dir = save_dir();
            let path = dir.join(format!("slot{}.myt", s.slot));
            let temporary = dir.join(format!("slot{}.tmp", s.slot));
            s.notice = match std::fs::create_dir_all(&dir)
                .and_then(|_| std::fs::write(&temporary, bytes))
                .and_then(|_| std::fs::rename(&temporary, &path))
            {
                Ok(()) => format!("Saved to slot {}", s.slot),
                Err(e) => format!("Save failed: {e}"),
            };
        }
        Control::Load => {
            match std::fs::read(save_dir().join(format!("slot{}.myt", s.slot)))
                .map_err(|e| e.to_string())
                .and_then(|b| Simulation::load(&b))
            {
                Ok(sim) => {
                    s.sim = sim;
                    s.replay_source = None;
                    s.selected = None;
                    s.scenario = s.sim.state().scenario as usize;
                    s.notice = format!("Loaded slot {}", s.slot);
                }
                Err(e) => s.notice = format!("Load failed: {e}"),
            }
        }
        Control::Quarantine
        | Control::Reopen
        | Control::Support
        | Control::Connect
        | Control::Disconnect => {
            if let Some(id) = s.selected {
                let action = match c {
                    Control::Quarantine => Some(Action::Quarantine(id)),
                    Control::Reopen => Some(Action::Reopen(id)),
                    Control::Support => Some(Action::Support(id)),
                    Control::Connect | Control::Disconnect => {
                        let disconnect = matches!(c, Control::Disconnect);
                        if let Some((first, mode)) = s.link_from {
                            if mode != disconnect {
                                s.link_from = Some((id, disconnect));
                                s.notice =
                                    "First endpoint changed. Select the second organism.".into();
                                None
                            } else if first == id {
                                s.notice = "Select a different organism".into();
                                None
                            } else {
                                s.link_from = None;
                                Some(if disconnect {
                                    Action::Disconnect(first, id)
                                } else {
                                    Action::Connect(first, id)
                                })
                            }
                        } else {
                            s.link_from = Some((id, disconnect));
                            s.notice =
                                "Select the second organism, then use the same action.".into();
                            None
                        }
                    }
                    _ => None,
                };
                if let Some(a) = action {
                    s.replay_source = None;
                    s.feedback = true;
                    s.sim.queue(a);
                    s.notice = "Intervention queued for next tick".into();
                }
            } else {
                s.notice = "Select an organism first".into();
            }
        }
    }
}
fn control_available(s: &Session, control: Control) -> bool {
    if s.scenario_menu {
        return matches!(control, Control::Scenario | Control::StartScenario);
    }
    if s.views {
        return control == Control::Views;
    }
    if s.analytics {
        return matches!(control, Control::Analytics | Control::AnalyticsNext);
    }
    if s.settings
        && !matches!(
            control,
            Control::Settings
                | Control::Motion
                | Control::Particles
                | Control::Sound
                | Control::Autosave
                | Control::Slot
                | Control::Interval
                | Control::Rewind
                | Control::Forward
        )
    {
        return false;
    }
    match control {
        Control::AnalyticsNext => s.analytics,
        Control::StartScenario => s.scenario_menu,
        Control::Motion
        | Control::Particles
        | Control::Sound
        | Control::Autosave
        | Control::Slot
        | Control::Interval
        | Control::Rewind
        | Control::Forward => s.settings,
        Control::Center
        | Control::ClearSelection
        | Control::Quarantine
        | Control::Reopen
        | Control::Support
        | Control::Connect
        | Control::Disconnect => {
            s.selected.is_some() && !s.analytics && !s.settings && !s.views && !s.scenario_menu
        }
        _ => true,
    }
}
#[allow(clippy::too_many_arguments)]
fn controls(
    mut s: ResMut<Session>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    buttons: Query<&Control, Added<Pressed>>,
    hovered_buttons: Query<&Hovered, With<Button>>,
    choices: Query<&interface::Choice, Added<Pressed>>,
    windows: Query<&Window>,
    camera: Query<(&Camera, &GlobalTransform), With<MapCamera>>,
    mut cam: Query<&mut Transform, With<MapCamera>>,
    mut wheel: MessageReader<bevy::input::mouse::MouseWheel>,
    mut scale: ResMut<bevy::ui::UiScale>,
    bindings: Res<Bindings>,
) {
    if std::env::var_os("MYCELIUM_CAPTURE").is_some() {
        return;
    }
    for c in &buttons {
        perform(&mut s, *c)
    }
    for choice in &choices {
        match *choice {
            interface::Choice::Overlay(index) => {
                s.overlay = index;
                s.views = false;
                s.notice = format!("View: {}", OVERLAYS[index]);
            }
            interface::Choice::Scenario(index) => s.scenario_preview = index,
        }
    }
    if keys.just_pressed(KeyCode::Escape) {
        if s.settings || s.views || s.scenario_menu || s.analytics {
            s.settings = false;
            s.views = false;
            s.scenario_menu = false;
            s.analytics = false;
        } else {
            s.selected = None;
        }
        s.focus = None;
    }
    if keys.just_pressed(KeyCode::Equal) {
        scale.0 = (scale.0 + 0.1).min(1.5);
    }
    if keys.just_pressed(KeyCode::Minus) {
        scale.0 = (scale.0 - 0.1).max(0.8);
    }
    if let Ok(window) = windows.single() {
        let max_scale = ((window.width() - 320.) / (interface::LEFT + interface::RIGHT))
            .min((window.height() - 240.) / (interface::TOP + interface::BOTTOM))
            .clamp(0.8, 1.5);
        scale.0 = scale.0.min(max_scale);
    }
    if keys.just_pressed(KeyCode::Tab) {
        let mut index = s.focus.unwrap_or(CONTROL_ORDER.len() - 1);
        for _ in 0..CONTROL_ORDER.len() {
            index = (index + 1) % CONTROL_ORDER.len();
            if control_available(&s, CONTROL_ORDER[index]) {
                s.focus = Some(index);
                break;
            }
        }
    }
    if keys.just_pressed(KeyCode::Enter)
        && let Some(i) = s.focus
        && control_available(&s, CONTROL_ORDER[i])
    {
        perform(&mut s, CONTROL_ORDER[i]);
    }
    if keys.just_pressed(bindings.0[5]) {
        perform(&mut s, Control::Analytics);
    }
    if keys.just_pressed(bindings.0[6]) {
        s.diagnostics = !s.diagnostics;
    }
    if keys.just_pressed(bindings.0[0]) {
        perform(&mut s, Control::Pause)
    }
    if keys.just_pressed(bindings.0[1]) {
        perform(&mut s, Control::Step)
    }
    if keys.just_pressed(bindings.0[2]) {
        perform(&mut s, Control::Overlay)
    }
    if keys.just_pressed(bindings.0[3]) {
        perform(&mut s, Control::Save)
    }
    if keys.just_pressed(bindings.0[4]) {
        perform(&mut s, Control::Load)
    }
    if keys.just_pressed(KeyCode::Home) {
        perform(&mut s, Control::Center);
    }
    if s.views || s.scenario_menu {
        let direction = if keys.just_pressed(KeyCode::ArrowUp) {
            -1
        } else if keys.just_pressed(KeyCode::ArrowDown) {
            1
        } else {
            0
        };
        if direction != 0 {
            if s.views {
                s.overlay =
                    (s.overlay as i32 + direction).rem_euclid(OVERLAYS.len() as i32) as usize;
            } else {
                s.scenario_preview = (s.scenario_preview as i32 + direction)
                    .rem_euclid(Scenario::ALL.len() as i32)
                    as usize;
            }
        }
    }
    let mut d = Vec2::ZERO;
    if keys.pressed(KeyCode::ArrowLeft) {
        d.x -= 1.
    }
    if keys.pressed(KeyCode::ArrowRight) {
        d.x += 1.
    }
    if keys.pressed(KeyCode::ArrowUp) {
        d.y += 1.
    }
    if keys.pressed(KeyCode::ArrowDown) {
        d.y -= 1.
    }
    let zoom = s.zoom;
    if !s.views && !s.scenario_menu && !s.settings && !s.analytics {
        s.pan += d * 5. * zoom;
    }
    let over_map = windows
        .single()
        .ok()
        .and_then(|w| {
            w.cursor_position()
                .map(|p| interface::viewport(w, scale.0).contains(p))
        })
        .unwrap_or(false);
    for w in wheel.read() {
        if over_map && !s.views && !s.settings && !s.scenario_menu && !s.analytics {
            s.zoom = (s.zoom * (1. - w.y * 0.12)).clamp(0.25, 4.);
        }
    }
    if mouse.just_pressed(MouseButton::Left)
        && !hovered_buttons.iter().any(|hover| hover.0)
        && let (Ok(w), Ok((c, t))) = (windows.single(), camera.single())
        && let Some(pos) = w.cursor_position()
        && interface::viewport(w, scale.0).contains(pos)
        && !s.analytics
        && !s.settings
        && !s.views
        && !s.scenario_menu
        && let Ok(point) = c.viewport_to_world_2d(t, pos)
    {
        let data = s.sim.organisms();
        let width = (data.len() as f32).sqrt().ceil();
        let nearest = data.iter().min_by(|a, b| {
            map_point(a, width)
                .distance_squared(point)
                .total_cmp(&map_point(b, width).distance_squared(point))
        });
        let viewport = interface::viewport(w, scale.0);
        let fit = (960. / viewport.width().max(120.))
            .max(700. / viewport.height().max(120.))
            .max(1.);
        if let Some(o) = nearest
            && map_point(o, width).distance(point) < 18. * s.zoom * fit
        {
            s.selected = Some(o.id);
            s.notice = "Organism selected".into();
        } else {
            s.selected = None;
            s.notice = "Selection cleared".into();
        }
    }
    if let Ok(mut t) = cam.single_mut() {
        let (fit, offset) = windows.single().map_or((1., Vec2::ZERO), |w| {
            let viewport = interface::viewport(w, scale.0);
            let fit = (960. / viewport.width().max(120.))
                .max(700. / viewport.height().max(120.))
                .max(1.);
            let center = viewport.center();
            (
                fit,
                Vec2::new(center.x - w.width() / 2., w.height() / 2. - center.y),
            )
        });
        let camera_scale = s.zoom * fit;
        t.translation.x = s.pan.x - offset.x * camera_scale;
        t.translation.y = s.pan.y - offset.y * camera_scale;
        t.scale = Vec3::splat(camera_scale);
    }
}
fn advance_sim(mut s: ResMut<Session>, time: Res<Time>) {
    s.fps = if time.delta_secs_f64() > 0. {
        1. / time.delta_secs_f64()
    } else {
        0.
    };
    if s.paused {
        s.elapsed = Duration::ZERO;
        return;
    }
    if let Some(tick) = std::env::var("MYCELIUM_CAPTURE_TICK")
        .ok()
        .and_then(|x| x.parse::<u64>().ok())
        && s.sim.state().tick >= tick
    {
        s.paused = true;
        return;
    }
    let speed = s.speed;
    s.elapsed += time.delta() * speed;
    let mut count = 0;
    while s.elapsed >= SEASON_TICK && count < 5 {
        s.elapsed -= SEASON_TICK;
        let start = std::time::Instant::now();
        s.sim.step();
        s.tick_ms = start.elapsed().as_secs_f64() * 1000.;
        count += 1;
    }
    if count == 5 {
        s.elapsed = s.elapsed.min(SEASON_TICK);
    }
    let tick = s.sim.state().tick;
    if s.autosave && tick > 0 && tick / s.auto_interval > s.last_auto / s.auto_interval {
        let dir = save_dir();
        let result = std::fs::create_dir_all(&dir)
            .and_then(|_| std::fs::write(dir.join("auto.myt"), s.sim.save()));
        if let Err(e) = result {
            s.notice = format!("Autosave failed: {e}");
        }
        s.last_auto = tick;
    }
}
fn map_point(o: &Organism, width: f32) -> Vec2 {
    // Stable coordinate jitter breaks the regular grid without affecting simulation.
    let mut rng = mycelium_simulation::Rng(o.id.wrapping_mul(0x9e3779b97f4a7c15));
    let j = (rng.next_u64() % 1000) as f32 / 1000. - 0.5;
    let k = (rng.next_u64() % 1000) as f32 / 1000. - 0.5;
    let u = (o.x as f32 - width / 2.) / (width / 2.).max(1.);
    let v = (width / 2. - o.y as f32) / (width / 2.).max(1.);
    Vec2::new(
        u * (1. - 0.42 * v * v).max(0.1).sqrt() * width * 5.5 + j * 4. - 16.,
        v * (1. - 0.42 * u * u).max(0.1).sqrt() * width * 4. + k * 4.,
    )
}
type RenderKey = (u64, u64, usize, Option<u64>);
// A single batched mesh carries the network. Rebuild at most five times a second.
fn strip(pos: &mut Vec<[f32; 3]>, colors: &mut Vec<[f32; 4]>, a: Vec2, b: Vec2, r: f32, c: Color) {
    let d = (b - a).normalize_or_zero();
    let n = Vec2::new(-d.y, d.x) * r;
    for p in [a - n, b - n, b + n, a - n, b + n, a + n] {
        pos.push([p.x, p.y, 0.]);
        colors.push(c.to_linear().to_f32_array());
    }
}
fn draw_map(
    mut g: Gizmos,
    s: Res<Session>,
    snapshot: Res<RenderSnapshot>,
    time: Res<Time>,
    mesh: Query<&Mesh2d, With<NetworkMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut last: Local<Option<RenderKey>>,
) {
    let key = (
        s.sim.state().seed,
        s.sim.state().tick / 4,
        s.overlay,
        s.selected,
    );
    if *last != Some(key) {
        *last = Some(key);
        let data = &snapshot.data;
        if data.is_empty() {
            return;
        }
        let width = (data.len() as f32).sqrt().ceil();
        let state = s.sim.state();
        let mut pos = Vec::new();
        let mut colors = Vec::new();
        let mut degree = std::collections::BTreeMap::<u64, usize>::new();
        let bridges = if s.overlay == 10 {
            mycelium_simulation::bridges(data, &state.edges)
        } else {
            Default::default()
        };
        let mut flows = std::collections::BTreeMap::<(u64, u64), i64>::new();
        if s.overlay == 5 {
            for &(a, b, _, n) in &state.flows {
                *flows.entry((a.min(b), a.max(b))).or_default() += n;
            }
        }
        for e in &state.edges {
            if !data[(e.a - 1) as usize].quarantine && !data[(e.b - 1) as usize].quarantine {
                *degree.entry(e.a).or_default() += 1;
                *degree.entry(e.b).or_default() += 1;
            }
        }
        for e in &state.edges {
            let oa = &data[(e.a - 1) as usize];
            let ob = &data[(e.b - 1) as usize];
            let a = map_point(oa, width);
            let b = map_point(ob, width);
            let color = if oa.quarantine || ob.quarantine {
                Color::srgb(0.39, 0.28, 0.49)
            } else if oa.blight == Blight::Infected || ob.blight == Blight::Infected {
                VIOLET
            } else if s.overlay == 5 {
                let amount = *flows.get(&(e.a, e.b)).unwrap_or(&0);
                if amount > 0 {
                    TEAL
                } else {
                    Color::srgb(0.07, 0.15, 0.13)
                }
            } else if s.overlay > 0 {
                let value = match s.overlay {
                    1..=4 => {
                        oa.stock[s.overlay - 1] as f32
                            / mycelium_simulation::capacity(oa.kind)[s.overlay - 1] as f32
                    }
                    6 => oa.health as f32 / 1000.,
                    7 => {
                        if oa.blight == Blight::Healthy {
                            0.1
                        } else {
                            0.95
                        }
                    }
                    8 => {
                        if oa.quarantine {
                            1.
                        } else {
                            0.1
                        }
                    }
                    9 => *degree.get(&oa.id).unwrap_or(&0) as f32 / 4.,
                    10 => {
                        if bridges.contains(&(e.a, e.b)) {
                            0.1
                        } else {
                            0.95
                        }
                    }
                    _ => {
                        let demand = mycelium_simulation::requirements(oa.kind, state.season());
                        (0..4)
                            .filter(|&i| demand[i] > 0 && oa.stock[i] < demand[i])
                            .count() as f32
                            / 4.
                    }
                };
                Color::srgb(
                    0.15 + 0.75 * value.min(1.),
                    0.25 + 0.55 * value.min(1.),
                    0.5 - 0.22 * value.min(1.),
                )
            } else if matches!(oa.kind, Kind::Root | Kind::RootSystem)
                || matches!(ob.kind, Kind::Root | Kind::RootSystem)
            {
                AMBER
            } else {
                let shade = (e.a.wrapping_mul(37) % 100) as f32 / 100.;
                Color::srgb(
                    0.12 + shade * 0.10,
                    0.40 + shade * 0.19,
                    0.35 + shade * 0.16,
                )
            };
            let delta = b - a;
            let bend = Vec2::new(-delta.y, delta.x).normalize_or_zero()
                * (((e.a.wrapping_mul(31) % 100) as f32 / 100.) - 0.5)
                * 2.4;
            let control = (a + b) * 0.5 + bend;
            let root = matches!(oa.kind, Kind::Root | Kind::RootSystem)
                || matches!(ob.kind, Kind::Root | Kind::RootSystem);
            let dim = if root {
                Color::srgb(0.22, 0.13, 0.055)
            } else {
                Color::srgb(0.055, 0.13, 0.12)
            };
            let radius = if root { 0.85 } else { 0.32 };
            let mut previous = a;
            for step in 1..=3 {
                let t = step as f32 / 3.;
                let point = a * (1. - t).powi(2) + control * (2. * (1. - t) * t) + b * t * t;
                strip(&mut pos, &mut colors, previous, point, radius * 2.5, dim);
                strip(&mut pos, &mut colors, previous, point, radius, color);
                previous = point;
            }
        }
        for o in data {
            let p = map_point(o, width);
            let color = if o.blight == Blight::Infected {
                VIOLET
            } else if matches!(o.kind, Kind::Root | Kind::RootSystem) {
                AMBER
            } else {
                TEAL
            };
            let r = if matches!(o.kind, Kind::Colony | Kind::RootSystem | Kind::Soil) {
                1.7
            } else {
                0.65
            };
            strip(
                &mut pos,
                &mut colors,
                p - Vec2::X * r,
                p + Vec2::X * r,
                r,
                color,
            );
            if o.quarantine || s.selected == Some(o.id) {
                let c = if o.quarantine { VIOLET } else { AMBER };
                for (a, b) in [
                    (Vec2::new(-4., -4.), Vec2::new(4., -4.)),
                    (Vec2::new(4., -4.), Vec2::new(4., 4.)),
                    (Vec2::new(4., 4.), Vec2::new(-4., 4.)),
                    (Vec2::new(-4., 4.), Vec2::new(-4., -4.)),
                ] {
                    strip(&mut pos, &mut colors, p + a, p + b, 0.6, c);
                }
            }
        }
        let mut result = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        result.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
        result.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
        if let Ok(handle) = mesh.single()
            && let Some(mut m) = meshes.get_mut(&handle.0)
        {
            *m = result;
        }
    }
    if s.motion && !s.paused {
        // Sample actual accepted transfers for animated flow indicators.
        let data = &snapshot.data;
        let width = (data.len() as f32).sqrt().ceil();
        for &(a, b, _, _) in s
            .sim
            .state()
            .flows
            .iter()
            .step_by(s.particle_stride)
            .take(256)
        {
            if let (Some(a), Some(b)) = (data.get((a - 1) as usize), data.get((b - 1) as usize)) {
                let t = (time.elapsed_secs() * 0.5 + (a.id % 13) as f32 / 13.).fract();
                let p = map_point(a, width).lerp(map_point(b, width), t);
                g.line_2d(p - Vec2::splat(0.7), p + Vec2::splat(0.7), TEAL);
            }
        }
    }
}
fn update_fields(
    s: Res<Session>,
    snapshot: Res<RenderSnapshot>,
    mut fields: Query<(&Field, &mut Text)>,
) {
    let data = &snapshot.data;
    let state = s.sim.state();
    let m = &state.metrics;
    for (f, mut t) in &mut fields {
        let text = match f {
            Field::Header => "Mycelium Treaty".into(),
            Field::Clock => format!(
                "{}  /  Year {}  /  Day {}",
                SEASONS[state.season()],
                state.year(),
                state.day()
            ),
            Field::RunState => if s.paused { "Paused" } else { "Live" }.into(),
            Field::PauseLabel => if s.paused { "Play" } else { "Pause" }.into(),
            Field::SpeedLabel => format!("{}× speed", s.speed),
            Field::MotionLabel => format!("Motion  {}", if s.motion { "on" } else { "off" }),
            Field::SoundLabel => format!("Sound  {}", if s.sound { "on" } else { "off" }),
            Field::AutosaveLabel => format!("Autosave  {}", if s.autosave { "on" } else { "off" }),
            Field::SlotLabel => format!("Save slot  {}", s.slot),
            Field::ParticleLabel => format!(
                "Particles  {}",
                match s.particle_stride {
                    5 => "high",
                    80 => "low",
                    _ => "medium",
                }
            ),
            Field::IntervalLabel => format!("Interval  {} ticks", s.auto_interval),
            Field::ViewCount => format!("{} / {} views", s.overlay + 1, OVERLAYS.len()),
            Field::LinkHint => s.link_from.map_or_else(
                || "Select an action for this organism.".into(),
                |(id, disconnect)| {
                    format!(
                        "{} from #{id}. Select another node and repeat the action.",
                        if disconnect { "Disconnect" } else { "Connect" }
                    )
                },
            ),
            Field::ScenarioPreview => format!(
                "{}\n{}",
                Scenario::ALL[s.scenario_preview].name(),
                Scenario::ALL[s.scenario_preview].objective()
            ),
            Field::InspectorHealth => data
                .iter()
                .find(|o| Some(o.id) == s.selected)
                .map_or_else(String::new, |o| format!("{:.1}%", o.health as f64 / 10.)),
            Field::InspectorStatus => {
                data.iter()
                    .find(|o| Some(o.id) == s.selected)
                    .map_or_else(String::new, |o| {
                        format!(
                            "Blight  {:?}  ·  Quarantine  {}",
                            o.blight,
                            if o.quarantine { "on" } else { "off" }
                        )
                    })
            }
            Field::InspectorNetwork => {
                data.iter()
                    .find(|o| Some(o.id) == s.selected)
                    .map_or_else(String::new, |o| {
                        format!(
                            "{} connections · Age {} · {}",
                            state
                                .edges
                                .iter()
                                .filter(|e| e.a == o.id || e.b == o.id)
                                .count(),
                            o.age,
                            SEASONS[state.season()]
                        )
                    })
            }
            Field::InspectorTransfer => s
                .selected
                .and_then(|id| {
                    state
                        .flows
                        .iter()
                        .rev()
                        .find(|(a, b, _, _)| *a == id || *b == id)
                })
                .map_or_else(
                    || "No transfer this tick".into(),
                    |(a, b, n, amount)| format!("#{a} → #{b} · {} {amount}", NAMES[*n]),
                ),
            Field::Health => format!("{:.1}%", m.health as f64 / 10.),
            Field::Overview => format!(
                "Organisms  {}\nInfected  {}\nComponents  {}",
                m.population, m.infected, m.components
            ),
            Field::Mode => OVERLAYS[s.overlay].into(),
            Field::Analytics => {
                let chars = b" .:-=+*#%@";
                let spark = |values: Vec<i64>, max: i64| {
                    values
                        .into_iter()
                        .map(|v| chars[((v.max(0) * 9 / max.max(1)) as usize).min(9)] as char)
                        .collect::<String>()
                };
                let history: Vec<_> = state.history.iter().rev().take(32).rev().collect();
                let page = s.analytics_page;
                let trend = |f: fn(&mycelium_simulation::Metrics) -> i64, max: i64| {
                    spark(history.iter().map(|v| f(v)).collect(), max)
                };
                let mut text = format!(
                    "Chart {}/4  ·  {}\n",
                    page + 1,
                    [
                        "Population and network",
                        "Nutrients",
                        "Blight and quarantine",
                        "Diversity and recovery"
                    ][page]
                );
                match page {
                    0 => {
                        text.push_str(&format!(
                            "Population {}  {}\n",
                            m.population,
                            trend(|v| v.population as i64, m.population as i64)
                        ));
                        text.push_str(&format!(
                            "Health {:.1}%  {}\n",
                            m.health as f64 / 10.,
                            trend(|v| v.health, 1000)
                        ));
                        text.push_str(&format!(
                            "Components {}  {}\n",
                            m.components,
                            trend(|v| v.components as i64, m.population as i64)
                        ));
                        text.push_str(&format!(
                            "Connections {}\nHealthy {} · Affected {}\n",
                            m.connections,
                            m.healthy,
                            m.exposed + m.infected + m.recovering + m.inactive
                        ));
                    }
                    1 => {
                        for (i, name) in NAMES.iter().enumerate() {
                            let max = history
                                .iter()
                                .map(|v| v.reserves[i])
                                .max()
                                .unwrap_or(1)
                                .max(m.reserves[i]);
                            text.push_str(&format!(
                                "{name} {}  {}\n    Produced {} · Consumed {}\n",
                                m.reserves[i],
                                spark(history.iter().map(|v| v.reserves[i]).collect(), max),
                                state.ledger.produced[i],
                                state.ledger.consumed[i]
                            ));
                        }
                        text.push_str(&format!(
                            "Season {} · Year {}\n",
                            SEASONS[state.season()],
                            state.year()
                        ));
                        let mut totals = [0_i64; 4];
                        let mut counts = [0_i64; 4];
                        for sample in &state.history {
                            totals[sample.season] += sample.reserves[3];
                            counts[sample.season] += 1;
                        }
                        text.push_str("Mean water by season\n");
                        for i in 0..4 {
                            if counts[i] > 0 {
                                text.push_str(&format!(
                                    "{} {}  ",
                                    SEASONS[i],
                                    totals[i] / counts[i]
                                ));
                            }
                        }
                        text.push('\n');
                    }
                    2 => {
                        text.push_str(&format!(
                            "Infected {}  {}\n",
                            m.infected,
                            trend(|v| v.infected as i64, m.population as i64)
                        ));
                        text.push_str(&format!(
                            "Exposed {} · Recovering {}\nInactive {}\n",
                            m.exposed, m.recovering, m.inactive
                        ));
                        text.push_str(&format!(
                            "Quarantined {}  {}\nBlocked connections {}\n",
                            m.quarantined,
                            trend(|v| v.quarantined as i64, m.population as i64),
                            m.blocked_connections
                        ));
                    }
                    _ => {
                        for (i, species) in mycelium_simulation::SPECIES.iter().enumerate() {
                            let count = m.species_counts[i];
                            let bar = (count * 20).checked_div(m.population).unwrap_or(0);
                            text.push_str(&format!(
                                "{}  {}  {}\n",
                                species.name,
                                count,
                                "█".repeat(bar)
                            ));
                        }
                        text.push_str(&format!(
                            "Recovering {} · Health {:.1}%\n{}\n",
                            m.recovering,
                            m.health as f64 / 10.,
                            trend(|v| v.health, 1000)
                        ));
                    }
                }
                text.push_str(match page {
                    0 => "Bars: health",
                    1 => "Bars: carbon reserves",
                    2 => "Bars: infected organisms",
                    _ => "Bars: recovering organisms",
                });
                text.push_str(" · 20 ticks per sample\nSpring teal · Summer amber · Autumn violet · Winter gray");
                text
            }
            Field::Diagnostics => {
                if s.diagnostics {
                    let errors: Vec<_> = (0..4)
                        .map(|i| {
                            m.reserves[i]
                                - (state.ledger.initial[i] + state.ledger.produced[i]
                                    - state.ledger.consumed[i]
                                    - state.ledger.lost[i])
                        })
                        .collect();
                    format!(
                        "FPS {:.0} | Tick {:.2} ms | #{}\nOrganisms {} | Edges {} | Cells {}\nHash {:016x} | RNG {:016x}\nConservation {:?} | Single-threaded\n{}",
                        s.fps,
                        s.tick_ms,
                        state.tick,
                        m.population,
                        state.edges.len(),
                        state.spatial.len(),
                        m.hash,
                        state.rng.0,
                        errors,
                        state
                            .events
                            .back()
                            .map_or("No recent events", |e| e.message.as_str())
                    )
                } else {
                    String::new()
                }
            }
            Field::Legend => match s.overlay {
                0 => "ROOTS  /  FUNGI  /  BLIGHT",
                1..=4 => "LOW  /  HIGH RESERVE FRACTION",
                5 => "DIM  /  ACTIVE TRANSFER",
                6 => "LOW  /  HIGH HEALTH",
                7 => "HEALTHY  /  AFFECTED",
                8 => "OPEN  /  QUARANTINED",
                9 => "LOW  /  HIGH DEGREE",
                10 => "BRIDGE  /  ALTERNATE PATH",
                _ => "LOW  /  HIGH DEFICIENCY",
            }
            .into(),
            Field::Scenarios => {
                let scenario = Scenario::ALL[s.scenario];
                format!(
                    "{}\n{}\n{}",
                    scenario.name(),
                    scenario.objective(),
                    if scenario.achieved(state) {
                        "Target reached"
                    } else {
                        "In progress"
                    }
                )
            }
            Field::Inspector => {
                data.iter()
                    .find(|o| Some(o.id) == s.selected)
                    .map_or_else(String::new, |o| {
                        format!(
                            "#{}  ·  {:?}\n{} · Colony {}",
                            o.id,
                            o.kind,
                            mycelium_simulation::SPECIES
                                [o.species as usize % mycelium_simulation::SPECIES.len()]
                            .name,
                            o.colony
                        )
                    })
            }
            Field::Activity => {
                let events = state
                    .events
                    .iter()
                    .rev()
                    .take(3)
                    .map(|e| format!("· {}", e.message))
                    .collect::<Vec<_>>();
                if events.is_empty() {
                    "No recent events.".into()
                } else {
                    events.join("\n")
                }
            }
            Field::Footer => {
                if s.notice.is_empty() {
                    "Select an organism to inspect its network.".to_owned()
                } else {
                    s.notice.clone()
                }
            }
        };
        if t.0 != text {
            t.0 = text;
        }
    }
}

#[derive(Resource)]
struct CaptureTarget(Handle<Image>);
fn capture(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut done: Local<bool>,
    target: Option<Res<CaptureTarget>>,
    session: Res<Session>,
) {
    let waiting_for_tick = std::env::var("MYCELIUM_CAPTURE_TICK")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .is_some_and(|tick| session.sim.state().tick < tick || !session.paused);
    if !*done && time.elapsed_secs() > 3. && !waiting_for_tick {
        if let Ok(path) = std::env::var("MYCELIUM_CAPTURE") {
            eprintln!(
                "Capture tick={} zoom={} pan={:?}",
                session.sim.state().tick,
                session.zoom,
                session.pan
            );
            use bevy::render::view::screenshot::{Screenshot, save_to_disk};
            commands
                .spawn(
                    target
                        .as_ref()
                        .map_or_else(Screenshot::primary_window, |t| {
                            Screenshot::image(t.0.clone())
                        }),
                )
                .observe(save_to_disk(path));
        }
        *done = true;
    }
}

#[derive(Component)]
struct Ambience {
    gain: f32,
    retiring: bool,
}
fn update_audio(
    mut commands: Commands,
    mut s: ResMut<Session>,
    assets: Res<AssetServer>,
    time: Res<Time>,
    mut existing: Query<(Entity, &mut Ambience, Option<&mut AudioSink>)>,
    mut previous: Local<Option<(bool, usize)>>,
    mut previous_alert: Local<bool>,
) {
    let metrics = &s.sim.state().metrics;
    let alert = metrics.infected.saturating_mul(20) >= metrics.population.max(1);
    if alert && !*previous_alert && s.sound {
        commands.spawn((
            AudioPlayer::new(assets.load("audio/alert.wav")),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.35)),
        ));
    }
    *previous_alert = alert;
    let season = s.sim.state().season();
    let key = (s.sound && !s.paused, season);
    if *previous != Some(key) {
        *previous = Some(key);
        for (_, mut ambience, _) in &mut existing {
            ambience.retiring = true;
        }
        if key.0 {
            let file = [
                "audio/spring.wav",
                "audio/summer.wav",
                "audio/autumn.wav",
                "audio/winter.wav",
            ][season];
            commands.spawn((
                Ambience {
                    gain: 0.,
                    retiring: false,
                },
                AudioPlayer::new(assets.load(file)),
                PlaybackSettings::LOOP.with_volume(Volume::Linear(0.)),
            ));
        }
    }
    for (entity, mut ambience, sink) in &mut existing {
        let delta = time.delta_secs() * 0.35;
        ambience.gain = if ambience.retiring {
            (ambience.gain - delta).max(0.)
        } else {
            (ambience.gain + delta).min(0.35)
        };
        if let Some(mut sink) = sink {
            sink.set_volume(Volume::Linear(ambience.gain));
        }
        if ambience.retiring && ambience.gain <= 0. {
            commands.entity(entity).despawn();
        }
    }
    if s.feedback {
        s.feedback = false;
        if s.sound {
            commands.spawn((
                AudioPlayer::new(assets.load("audio/intervention.wav")),
                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.35)),
            ));
        }
    }
}

fn focus_style(
    s: Res<Session>,
    mut buttons: Query<(
        &Control,
        &Hovered,
        Option<&interface::PrimaryAction>,
        &mut BackgroundColor,
    )>,
    mut choices: Query<(&Hovered, &interface::Choice, &mut BackgroundColor), Without<Control>>,
) {
    for (c, hover, primary, mut background) in &mut buttons {
        let focused = s.focus.is_some_and(|i| CONTROL_ORDER[i] == *c);
        let color = if focused {
            Color::srgb(0.12, 0.32, 0.32)
        } else if hover.0 {
            Color::srgb(0.13, 0.23, 0.30)
        } else if primary.is_some() {
            Color::srgb(0.10, 0.29, 0.28)
        } else {
            SURFACE
        };
        if background.0 != color {
            background.0 = color;
        }
    }
    for (hover, choice, mut background) in &mut choices {
        let selected = match *choice {
            interface::Choice::Overlay(index) => index == s.overlay,
            interface::Choice::Scenario(index) => index == s.scenario_preview,
        };
        background.0 = if selected {
            Color::srgb(0.10, 0.29, 0.28)
        } else if hover.0 {
            Color::srgb(0.13, 0.23, 0.30)
        } else {
            SURFACE
        };
    }
}

#[derive(Component)]
struct AnalyticsPanel;
fn analytics_visibility(s: Res<Session>, mut panels: Query<&mut Node, With<AnalyticsPanel>>) {
    for mut node in &mut panels {
        let display = if s.analytics {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
}

#[derive(Resource, Default)]
struct RenderSnapshot {
    key: Option<(u64, u64, u64)>,
    data: Vec<Organism>,
}
fn refresh_snapshot(mut s: ResMut<Session>, mut snapshot: ResMut<RenderSnapshot>) {
    let state = s.sim.state();
    let key = (state.seed, state.tick, state.metrics.hash);
    if snapshot.key != Some(key) {
        snapshot.data = s.sim.organisms();
        snapshot.key = Some(key);
    }
}

fn save_dir() -> std::path::PathBuf {
    if let Some(path) = std::env::var_os("MYCELIUM_SAVE_DIR") {
        return path.into();
    }
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
    home.map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join(".mycelium-treaty")
        .join("saves")
}

fn apply_fonts(assets: Res<AssetServer>, mut fonts: Query<&mut TextFont, Added<TextFont>>) {
    let font = assets.load("fonts/IBMPlexSans-Regular.ttf");
    for mut f in &mut fonts {
        f.font = font.clone().into();
    }
}

#[derive(Resource)]
struct Bindings([KeyCode; 7]);
impl Bindings {
    fn load() -> Self {
        let mut keys = [
            KeyCode::Space,
            KeyCode::Period,
            KeyCode::KeyV,
            KeyCode::KeyS,
            KeyCode::KeyL,
            KeyCode::KeyH,
            KeyCode::KeyD,
        ];
        let names = [
            "pause",
            "step",
            "overlay",
            "save",
            "load",
            "analytics",
            "diagnostics",
        ];
        if let Ok(text) = std::fs::read_to_string(save_dir().join("keybindings.txt")) {
            for line in text.lines() {
                if let Some((name, value)) = line.split_once('=') {
                    let code = match value.trim() {
                        "Space" => Some(KeyCode::Space),
                        "Period" => Some(KeyCode::Period),
                        "A" => Some(KeyCode::KeyA),
                        "B" => Some(KeyCode::KeyB),
                        "C" => Some(KeyCode::KeyC),
                        "D" => Some(KeyCode::KeyD),
                        "E" => Some(KeyCode::KeyE),
                        "F" => Some(KeyCode::KeyF),
                        "G" => Some(KeyCode::KeyG),
                        "H" => Some(KeyCode::KeyH),
                        "I" => Some(KeyCode::KeyI),
                        "J" => Some(KeyCode::KeyJ),
                        "K" => Some(KeyCode::KeyK),
                        "L" => Some(KeyCode::KeyL),
                        "M" => Some(KeyCode::KeyM),
                        "N" => Some(KeyCode::KeyN),
                        "O" => Some(KeyCode::KeyO),
                        "P" => Some(KeyCode::KeyP),
                        "Q" => Some(KeyCode::KeyQ),
                        "R" => Some(KeyCode::KeyR),
                        "S" => Some(KeyCode::KeyS),
                        "T" => Some(KeyCode::KeyT),
                        "U" => Some(KeyCode::KeyU),
                        "V" => Some(KeyCode::KeyV),
                        "W" => Some(KeyCode::KeyW),
                        "X" => Some(KeyCode::KeyX),
                        "Y" => Some(KeyCode::KeyY),
                        "Z" => Some(KeyCode::KeyZ),
                        _ => None,
                    };
                    if let (Some(i), Some(code)) =
                        (names.iter().position(|n| *n == name.trim()), code)
                    {
                        keys[i] = code;
                    }
                }
            }
        }
        Self(keys)
    }
}

fn asset_directory() -> String {
    let packaged = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.join("assets")));
    let root = std::env::var_os("BEVY_ASSET_ROOT")
        .map(|p| std::path::PathBuf::from(p).join("assets"))
        .or_else(|| packaged.filter(|p| p.is_dir()))
        .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets"));
    root.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> Session {
        Session {
            sim: Simulation::new(42, Scenario::FirstConnections, 40, 20),
            paused: false,
            speed: 1,
            elapsed: Duration::ZERO,
            selected: None,
            overlay: 0,
            scenario: 0,
            notice: String::new(),
            zoom: 1.,
            pan: Vec2::ZERO,
            motion: true,
            particle_stride: 20,
            autosave: false,
            slot: 1,
            auto_interval: 1200,
            last_auto: 0,
            sound: false,
            feedback: false,
            focus: None,
            diagnostics: false,
            tick_ms: 0.,
            fps: 0.,
            analytics: false,
            settings: false,
            views: false,
            scenario_menu: false,
            scenario_preview: 0,
            analytics_page: 0,
            link_from: None,
            replay_source: None,
        }
    }

    #[test]
    fn navigation_and_selection_controls_follow_context() {
        let mut s = session();
        assert!(!control_available(&s, Control::Quarantine));
        perform(&mut s, Control::Scenario);
        assert!(control_available(&s, Control::StartScenario));
        assert!(!control_available(&s, Control::Save));
        perform(&mut s, Control::Scenario);
        assert!(!s.scenario_menu);
        perform(&mut s, Control::Views);
        assert!(s.views);
        perform(&mut s, Control::Settings);
        assert!(s.settings && !s.views);
        perform(&mut s, Control::Settings);
        s.selected = Some(10);
        perform(&mut s, Control::Center);
        assert_eq!(s.zoom, 0.75);
        perform(&mut s, Control::ResetView);
        assert_eq!(s.zoom, 1.);
        perform(&mut s, Control::ClearSelection);
        assert!(s.selected.is_none());
    }

    #[test]
    fn analytics_particles_and_replay_controls() {
        let mut s = session();
        perform(&mut s, Control::Analytics);
        assert!(s.analytics);
        for page in [1, 2, 3, 0] {
            perform(&mut s, Control::AnalyticsNext);
            assert_eq!(s.analytics_page, page);
        }
        for stride in [5, 80, 20] {
            perform(&mut s, Control::Particles);
            assert_eq!(s.particle_stride, stride);
        }
        for _ in 0..120 {
            s.sim.step();
        }
        let hash = s.sim.state().metrics.hash;
        perform(&mut s, Control::Rewind);
        assert_eq!(s.sim.state().tick, 20);
        perform(&mut s, Control::Forward);
        assert_eq!(s.sim.state().tick, 120);
        assert_eq!(s.sim.state().metrics.hash, hash);
    }

    #[test]
    fn desktop_controls_change_live_state() {
        let mut s = session();
        perform(&mut s, Control::Pause);
        assert!(s.paused);
        perform(&mut s, Control::Step);
        assert_eq!(s.sim.state().tick, 1);
        perform(&mut s, Control::Speed);
        assert_eq!(s.speed, 2);
        perform(&mut s, Control::Overlay);
        assert_eq!(s.overlay, 1);
        perform(&mut s, Control::Motion);
        assert!(!s.motion);
        perform(&mut s, Control::Sound);
        assert!(s.sound);
        perform(&mut s, Control::Autosave);
        assert!(s.autosave);
        perform(&mut s, Control::Interval);
        assert_eq!(s.auto_interval, 2400);
        perform(&mut s, Control::Slot);
        assert_eq!(s.slot, 2);
        s.selected = Some(10);
        perform(&mut s, Control::Quarantine);
        s.sim.step();
        assert!(
            s.sim
                .organisms()
                .iter()
                .find(|o| o.id == 10)
                .unwrap()
                .quarantine
        );
        perform(&mut s, Control::Reopen);
        perform(&mut s, Control::Support);
        s.sim.step();
        assert!(
            !s.sim
                .organisms()
                .iter()
                .find(|o| o.id == 10)
                .unwrap()
                .quarantine
        );
        perform(&mut s, Control::Connect);
        s.selected = Some(39);
        perform(&mut s, Control::Connect);
        s.sim.step();
        assert!(s.sim.state().edges.iter().any(|e| e.a == 10 && e.b == 39));
        s.selected = Some(10);
        perform(&mut s, Control::Disconnect);
        s.selected = Some(39);
        perform(&mut s, Control::Disconnect);
        s.sim.step();
        assert!(!s.sim.state().edges.iter().any(|e| e.a == 10 && e.b == 39));
        perform(&mut s, Control::Scenario);
        assert!(s.scenario_menu);
        assert_eq!(s.sim.state().scenario, Scenario::FirstConnections);
        s.scenario_preview = 1;
        perform(&mut s, Control::StartScenario);
        assert_eq!(s.sim.state().scenario, Scenario::Thaw);
    }
}

#[derive(Component)]
struct Timeline;
#[derive(Component)]
struct TimelineFill;
#[derive(Component)]
struct TimelineMarker(usize);
fn update_timeline(
    s: Res<Session>,
    mut fill: Query<&mut Node, With<TimelineFill>>,
    mut markers: Query<(&TimelineMarker, &mut Node), Without<TimelineFill>>,
) {
    let state = s.sim.state();
    let year = state.season_length * 4;
    if let Ok(mut node) = fill.single_mut() {
        let value = (state.tick % year) as f32 / year as f32 * 100.;
        node.width = percent(value);
    }
    for (marker, mut node) in &mut markers {
        if let Some(event) = state.events.iter().rev().nth(marker.0) {
            node.display = Display::Flex;
            node.left = percent((event.tick % year) as f32 / year as f32 * 100.);
        } else {
            node.display = Display::None;
        }
    }
}

#[derive(Component)]
struct AnalyticsBar(usize);

fn update_analytics_bars(
    s: Res<Session>,
    mut bars: Query<(&AnalyticsBar, &mut Node, &mut BackgroundColor)>,
) {
    if !s.analytics {
        return;
    }
    let state = s.sim.state();
    let history: Vec<_> = state.history.iter().rev().take(32).rev().collect();
    let value = |m: &mycelium_simulation::Metrics| match s.analytics_page {
        0 => m.health,
        1 => m.reserves[0],
        2 => m.infected as i64,
        _ => m.recovering as i64,
    };
    let max = history.iter().map(|m| value(m)).max().unwrap_or(1).max(1);
    for (bar, mut node, mut color) in &mut bars {
        let sample = bar
            .0
            .checked_sub(32 - history.len())
            .and_then(|i| history.get(i));
        if let Some(m) = sample {
            node.height = percent((value(m) as f32 / max as f32 * 100.).clamp(1., 100.));
            color.0 = [TEAL, AMBER, VIOLET, MUTED][m.season];
        } else {
            node.height = percent(0);
        }
    }
}

#[derive(Component)]
struct HistoryBar(usize);
fn update_history_bars(s: Res<Session>, mut bars: Query<(&HistoryBar, &mut Node)>) {
    let history = &s.sim.state().history;
    for (bar, mut node) in &mut bars {
        let offset = 15 - bar.0;
        let health = history
            .len()
            .checked_sub(offset + 1)
            .and_then(|i| history.get(i))
            .map_or(0, |m| m.health);
        node.height = percent(health.clamp(0, 1000) as f32 / 10.);
    }
}
