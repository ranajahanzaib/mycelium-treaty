//! Deterministic, integer-only ecological simulation. All iteration is ordered by stable ID.
use bevy_ecs::prelude::*;
use bevy_ecs::schedule::{Schedule, SingleThreadedExecutor};
use std::collections::{BTreeMap, VecDeque};

pub const RESOURCES: usize = 4;
#[derive(Clone, Copy, Debug)]
pub struct SpeciesProfile {
    pub name: &'static str,
    pub carbon_yield: i64,
    pub mineral_yield: i64,
    pub blight_resistance: u64,
}
/// Fictional species traits, expressed in per-mille units.
pub const SPECIES: [SpeciesProfile; 3] = [
    SpeciesProfile {
        name: "Amber lace",
        carbon_yield: 1100,
        mineral_yield: 900,
        blight_resistance: 1000,
    },
    SpeciesProfile {
        name: "Glass thread",
        carbon_yield: 900,
        mineral_yield: 1150,
        blight_resistance: 1250,
    },
    SpeciesProfile {
        name: "Moss veil",
        carbon_yield: 1000,
        mineral_yield: 1000,
        blight_resistance: 800,
    },
];
pub const NAMES: [&str; 4] = ["Carbon", "Nitrogen", "Phosphorus", "Water"];
pub type Stock = [i64; RESOURCES];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Root,
    Hypha,
    Colony,
    RootSystem,
    Decomposer,
    Soil,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blight {
    Healthy,
    Exposed,
    Infected,
    Recovering,
    Inactive,
}
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct Organism {
    pub id: u64,
    pub kind: Kind,
    pub species: u8,
    pub colony: u64,
    pub x: i32,
    pub y: i32,
    pub stock: Stock,
    pub health: i64,
    pub blight: Blight,
    pub exposure: u16,
    pub quarantine: bool,
    pub age: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edge {
    pub a: u64,
    pub b: u64,
    pub capacity: i64,
    pub enabled: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Quarantine(u64),
    Reopen(u64),
    Support(u64),
    Connect(u64, u64),
    Disconnect(u64, u64),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub tick: u64,
    pub action: Action,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    FirstConnections,
    Thaw,
    DrySeason,
    SilentBlight,
    FracturedForest,
    DeepRoots,
    Sandbox,
}
impl Scenario {
    pub const ALL: [Self; 7] = [
        Self::FirstConnections,
        Self::Thaw,
        Self::DrySeason,
        Self::SilentBlight,
        Self::FracturedForest,
        Self::DeepRoots,
        Self::Sandbox,
    ];
    /// Ecological targets remain visible after completion so play can continue.
    pub fn achieved(self, state: &State) -> bool {
        let m = &state.metrics;
        let healthy = m.health >= 700;
        let connected = m.components <= m.population.div_ceil(10).max(1);
        match self {
            Self::FirstConnections => {
                healthy
                    && connected
                    && state
                        .recording
                        .iter()
                        .any(|c| matches!(c.action, Action::Connect(..)))
            }
            Self::Thaw => healthy && (1..4).all(|i| m.reserves[i] >= state.ledger.initial[i]),
            Self::DrySeason => healthy && m.reserves[3] >= state.ledger.initial[3],
            Self::SilentBlight => healthy && m.infected == 0 && m.quarantined > 0,
            Self::FracturedForest => healthy && connected,
            Self::DeepRoots => {
                m.health >= 750 && connected && state.tick >= state.season_length * 4
            }
            Self::Sandbox => false,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::FirstConnections => "First Connections",
            Self::Thaw => "The Thaw",
            Self::DrySeason => "Dry Season",
            Self::SilentBlight => "Silent Blight",
            Self::FracturedForest => "Fractured Forest",
            Self::DeepRoots => "Deep Roots",
            Self::Sandbox => "Sandbox",
        }
    }
    pub fn objective(self) -> &'static str {
        match self {
            Self::FirstConnections => "Connect roots and fungi while sustaining health.",
            Self::Thaw => "Restore reserves after winter depletion.",
            Self::DrySeason => "Maintain moisture through the drought.",
            Self::SilentBlight => "Contain infection while maintaining supply.",
            Self::FracturedForest => "Reconnect isolated network components.",
            Self::DeepRoots => "Sustain a large connected ecosystem.",
            Self::Sandbox => "Explore a configurable ecosystem.",
        }
    }
}
/// SplitMix64, with wrapping arithmetic and a fixed increment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rng(pub u64);
impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ledger {
    pub initial: Stock,
    pub produced: Stock,
    pub consumed: Stock,
    pub lost: Stock,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Metrics {
    pub tick: u64,
    pub season: usize,
    pub species_counts: [usize; 3],
    pub exposed: usize,
    pub recovering: usize,
    pub inactive: usize,
    pub blocked_connections: usize,
    pub population: usize,
    pub healthy: usize,
    pub infected: usize,
    pub quarantined: usize,
    pub reserves: Stock,
    pub components: usize,
    pub connections: usize,
    pub health: i64,
    pub moved: Stock,
    pub hash: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub tick: u64,
    pub message: String,
}
#[derive(Resource)]
pub struct State {
    pub flows: Vec<(u64, u64, usize, i64)>,
    pub seed: u64,
    pub initial_population: usize,
    pub rng: Rng,
    pub tick: u64,
    pub season_length: u64,
    pub scenario: Scenario,
    pub next_id: u64,
    pub edges: Vec<Edge>,
    pub ledger: Ledger,
    pub pending: Vec<Command>,
    pub recording: Vec<Command>,
    pub metrics: Metrics,
    pub history: VecDeque<Metrics>,
    pub events: VecDeque<Event>,
    pub spatial: BTreeMap<(i32, i32), Vec<u64>>,
}
impl State {
    pub fn season(&self) -> usize {
        ((self.tick / self.season_length) % 4) as usize
    }
    pub fn day(&self) -> u64 {
        self.tick % (self.season_length * 4) + 1
    }
    pub fn year(&self) -> u64 {
        self.tick / (self.season_length * 4) + 1
    }
    fn event(&mut self, message: impl Into<String>) {
        self.events.push_back(Event {
            tick: self.tick,
            message: message.into(),
        });
        if self.events.len() > 128 {
            self.events.pop_front();
        }
    }
}
pub const SEASONS: [&str; 4] = ["Spring", "Summer", "Autumn", "Winter"];
pub fn capacity(kind: Kind) -> Stock {
    match kind {
        Kind::Root => [500, 120, 90, 220],
        Kind::Hypha => [180, 250, 160, 300],
        Kind::Colony => [400, 400, 240, 450],
        Kind::RootSystem => [600, 220, 160, 350],
        Kind::Decomposer => [200, 300, 240, 200],
        Kind::Soil => [300, 900, 600, 1000],
    }
}
fn demand(kind: Kind, season: usize) -> Stock {
    match kind {
        Kind::Root | Kind::RootSystem => [2, 3, 2, if season == 1 { 7 } else { 3 }],
        Kind::Hypha | Kind::Colony => [3, 1, 1, 2],
        Kind::Decomposer => [2, 0, 0, 1],
        Kind::Soil => [0; 4],
    }
}
fn snapshot(world: &mut World) -> Vec<Organism> {
    let mut q = world.query::<&Organism>();
    let mut v: Vec<_> = q.iter(world).cloned().collect();
    v.sort_unstable_by_key(|o| o.id);
    v
}
fn replace(world: &mut World, data: &[Organism]) {
    let map: BTreeMap<_, _> = {
        let mut q = world.query::<(Entity, &Organism)>();
        q.iter(world).map(|(e, o)| (o.id, e)).collect()
    };
    for o in data {
        if let Some(e) = map.get(&o.id) {
            world.entity_mut(*e).insert(o.clone());
        }
    }
}
fn apply_actions(world: &mut World) {
    let tick = world.resource::<State>().tick;
    let actions = {
        let mut s = world.resource_mut::<State>();
        let mut ready = Vec::new();
        s.pending.retain(|c| {
            if c.tick <= tick {
                ready.push(c.clone());
                false
            } else {
                true
            }
        });
        ready
    };
    if actions.is_empty() {
        return;
    }
    let mut data = snapshot(world);
    for cmd in actions {
        let mut s = world.resource_mut::<State>();
        match cmd.action {
            Action::Quarantine(id) | Action::Reopen(id) => {
                let on = matches!(cmd.action, Action::Quarantine(_));
                if let Some(origin) = data.iter().find(|o| o.id == id).map(|o| (o.x, o.y)) {
                    for o in &mut data {
                        if (o.x - origin.0).abs() <= 2 && (o.y - origin.1).abs() <= 2 {
                            o.quarantine = on;
                        }
                    }
                    s.event(if on {
                        "Quarantine region established"
                    } else {
                        "Region reopened"
                    });
                }
            }
            Action::Support(id) => {
                // Support draws from existing soil reserves through an explicit transfer.
                if let Some(i) = data.iter().position(|o| o.id == id)
                    && let Some(j) = data
                        .iter()
                        .enumerate()
                        .filter(|(_, o)| o.kind == Kind::Soil && o.id != id && !o.quarantine)
                        .min_by_key(|(_, o)| {
                            ((o.x - data[i].x).abs() + (o.y - data[i].y).abs(), o.id)
                        })
                        .map(|(j, _)| j)
                {
                    for n in 0..4 {
                        let amount = 20
                            .min(data[j].stock[n])
                            .min(capacity(data[i].kind)[n] - data[i].stock[n]);
                        data[j].stock[n] -= amount;
                        data[i].stock[n] += amount;
                    }
                    s.event("Restoration support transferred");
                }
            }
            Action::Connect(a, b) => {
                let (a, b) = (a.min(b), a.max(b));
                if a != b
                    && data.iter().any(|o| o.id == a)
                    && data.iter().any(|o| o.id == b)
                    && !s.edges.iter().any(|e| e.a == a && e.b == b)
                {
                    s.edges.push(Edge {
                        a,
                        b,
                        capacity: 12,
                        enabled: true,
                    });
                    s.edges.sort_unstable_by_key(|e| (e.a, e.b));
                    s.event("New symbiotic connection");
                }
            }
            Action::Disconnect(a, b) => {
                let (a, b) = (a.min(b), a.max(b));
                s.edges.retain(|e| e.a != a || e.b != b);
                s.event("Connection removed");
            }
        }
    }
    replace(world, &data);
}
fn advance(world: &mut World) {
    let mut data = snapshot(world);
    let mut s = world.resource_mut::<State>();
    s.tick += 1;
    let season = s.season();
    let mut moved = [0; 4];
    s.flows.clear();
    let mut demands = vec![[0; 4]; data.len()];
    for (i, o) in data.iter_mut().enumerate() {
        o.age += 1;
        if o.blight == Blight::Inactive {
            continue;
        }
        let cap = capacity(o.kind);
        let mut production = match o.kind {
            Kind::Root | Kind::RootSystem => [[8, 11, 5, 1][season], 0, 0, 0],
            Kind::Soil => [
                0,
                [2, 1, 6, 1][season],
                [1, 1, 4, 1][season],
                [5, 0, 3, 2][season],
            ],
            Kind::Decomposer => [0, 3, 2, 0],
            _ => [0; 4],
        };
        let profile = SPECIES[o.species as usize % SPECIES.len()];
        production[0] = (production[0] * profile.carbon_yield + 500) / 1000;
        for p in &mut production[1..3] {
            *p = (*p * profile.mineral_yield + 500) / 1000;
        }
        for n in 0..4 {
            let p = production[n].min(cap[n] - o.stock[n]);
            o.stock[n] += p;
            s.ledger.produced[n] += p;
        }
        demands[i] = demand(o.kind, season);
    }
    let index: BTreeMap<_, _> = data.iter().enumerate().map(|(i, o)| (o.id, i)).collect();
    let mut proposals = Vec::new();
    for e in &s.edges {
        if !e.enabled {
            continue;
        }
        let (Some(&a), Some(&b)) = (index.get(&e.a), index.get(&e.b)) else {
            continue;
        };
        if data[a].quarantine
            || data[b].quarantine
            || data[a].blight == Blight::Inactive
            || data[b].blight == Blight::Inactive
        {
            continue;
        }
        for n in 0..4 {
            let ca = capacity(data[a].kind)[n];
            let cb = capacity(data[b].kind)[n];
            let diff = data[a].stock[n] * cb - data[b].stock[n] * ca;
            if diff > 0 && !(n == 0 && data[b].kind == Kind::Soil) {
                proposals.push((a, b, n, e.capacity))
            } else if diff < 0 && !(n == 0 && data[a].kind == Kind::Soil) {
                proposals.push((b, a, n, e.capacity))
            }
        }
    }
    // Reserve against the pre-transfer snapshot. Stable edge and nutrient ordering breaks ties.
    let mut outgoing = vec![[0; 4]; data.len()];
    let mut incoming = vec![[0; 4]; data.len()];
    // Rotate stable proposal order each tick to avoid permanent priority at bottlenecks.
    if !proposals.is_empty() {
        let offset = (s.tick % proposals.len() as u64) as usize;
        proposals.rotate_left(offset);
    }
    for (a, b, n, limit) in proposals {
        let ca = capacity(data[a].kind)[n];
        let cb = capacity(data[b].kind)[n];
        let balance = (data[a].stock[n] * cb - data[b].stock[n] * ca) / (ca + cb);
        let available = (data[a].stock[n] - demands[a][n] - outgoing[a][n]).max(0);
        let room = (cb - data[b].stock[n] - incoming[b][n]).max(0);
        let amount = balance.min(limit).min(available).min(room).max(0);
        outgoing[a][n] += amount;
        let loss = amount / 10;
        incoming[b][n] += amount - loss;
        s.ledger.lost[n] += loss;
        moved[n] += amount - loss;
        if amount > 0 {
            s.flows.push((data[a].id, data[b].id, n, amount - loss));
        }
    }
    for (i, o) in data.iter_mut().enumerate() {
        for n in 0..4 {
            o.stock[n] += incoming[i][n] - outgoing[i][n];
            let used = o.stock[n].min(demands[i][n]);
            o.stock[n] -= used;
            s.ledger.consumed[n] += used;
        }
    }
    // Transmission uses the previous blight states, including spatial neighbors.
    let previous: Vec<_> = data.iter().map(|o| o.blight).collect();
    let mut exposed = vec![false; data.len()];
    for e in &s.edges {
        if !e.enabled {
            continue;
        }
        let (Some(&a), Some(&b)) = (index.get(&e.a), index.get(&e.b)) else {
            continue;
        };
        if data[a].quarantine || data[b].quarantine {
            continue;
        }
        if previous[a] == Blight::Infected {
            exposed[b] = true
        }
        if previous[b] == Blight::Infected {
            exposed[a] = true
        }
    }
    for (i, o) in data.iter().enumerate() {
        if previous[i] != Blight::Infected || o.quarantine {
            continue;
        }
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some(ids) = s
                    .spatial
                    .get(&(o.x.div_euclid(8) + dx, o.y.div_euclid(8) + dy))
                {
                    for id in ids {
                        if let Some(&j) = index.get(id)
                            && !data[j].quarantine
                            && (data[j].x - o.x).abs() <= 3
                            && (data[j].y - o.y).abs() <= 3
                        {
                            exposed[j] = true
                        }
                    }
                }
            }
        }
    }
    for (i, o) in data.iter_mut().enumerate() {
        // Fictional susceptibility varies with season and local water stress.
        // Integer denominators keep the simulation reproducible across platforms.
        let vulnerability = [100_u64, 125, 90, 75][season];
        let water_factor = if o.stock[3] * 4 < capacity(o.kind)[3] {
            125
        } else {
            100
        };
        let resistance = SPECIES[o.species as usize % SPECIES.len()].blight_resistance;
        let interval = (32 * resistance * 10_000 / (1000 * vulnerability * water_factor)).max(1);
        match previous[i] {
            Blight::Healthy
                if exposed[i]
                    && !o.quarantine
                    && Rng(o.id.wrapping_mul(0x9e3779b97f4a7c15) ^ s.tick)
                        .next_u64()
                        .is_multiple_of(interval) =>
            {
                o.exposure = 1;
                o.blight = Blight::Exposed;
            }
            Blight::Exposed => {
                o.exposure += 1;
                if o.exposure >= 3 {
                    o.blight = Blight::Infected;
                    o.exposure = 0;
                }
            }
            Blight::Infected => {
                o.exposure += 1;
                if o.exposure >= 20 {
                    o.blight = Blight::Recovering;
                    o.exposure = 0;
                }
            }
            Blight::Recovering => {
                o.exposure += 1;
                if o.exposure >= 8 {
                    o.blight = Blight::Healthy;
                    o.exposure = 0;
                }
            }
            _ => {}
        }
        let deficient = (0..4).any(|n| o.stock[n] < demands[i][n]);
        if o.blight == Blight::Infected || deficient {
            o.health = (o.health - 2).max(0)
        } else {
            o.health = (o.health + 1).min(1000)
        }
        if o.health == 0 {
            o.blight = Blight::Inactive;
        }
    }
    let metrics = measure(&data, &s.edges, moved);
    s.metrics = metrics;

    replace(world, &data);
}
// Budding splits existing reserves, preserving the nutrient ledger. Stable ID order
// determines which healthy organisms reproduce when the population limit is reached.
fn grow(world: &mut World) {
    let tick = world.resource::<State>().tick;
    if !tick.is_multiple_of(200) {
        return;
    }
    let mut data = snapshot(world);
    if data.len() >= 25_000 {
        return;
    }
    let population = data.len();
    let mut children = Vec::new();
    let mut s = world.resource_mut::<State>();
    if s.season() != 0 && s.season() != 2 {
        return;
    }
    for o in &mut data {
        if children.len() + population >= 25_000 {
            break;
        }
        if !matches!(o.kind, Kind::Hypha | Kind::Root)
            || o.health < 850
            || o.quarantine
            || o.blight != Blight::Healthy
            || o.stock[0] < 100
            || o.id % 100 != tick % 100
        {
            continue;
        }
        let mut child = o.clone();
        child.id = s.next_id;
        s.next_id += 1;
        child.x += if child.id % 2 == 0 { 1 } else { -1 };
        child.y += if child.id % 3 == 0 { 1 } else { -1 };
        child.age = 0;
        child.health = 800;
        for n in 0..4 {
            child.stock[n] = o.stock[n] / 2;
            o.stock[n] -= child.stock[n];
        }
        s.edges.push(Edge {
            a: o.id,
            b: child.id,
            capacity: 8,
            enabled: true,
        });
        s.spatial
            .entry((child.x.div_euclid(8), child.y.div_euclid(8)))
            .or_default()
            .push(child.id);
        children.push(child);
    }
    if !children.is_empty() {
        s.event(format!("{} new growth segments", children.len()));
    }
    replace(world, &data);
    for child in children {
        world.spawn(child);
    }
}
fn measure(data: &[Organism], edges: &[Edge], moved: Stock) -> Metrics {
    let mut m = Metrics {
        population: data.len(),
        moved,
        ..Default::default()
    };
    let mut parent: Vec<usize> = (0..data.len()).collect();
    let ids: BTreeMap<_, _> = data.iter().enumerate().map(|(i, o)| (o.id, i)).collect();
    fn root(p: &mut [usize], mut i: usize) -> usize {
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i];
        }
        i
    }
    for o in data {
        m.species_counts[o.species as usize % SPECIES.len()] += 1;
        match o.blight {
            Blight::Exposed => m.exposed += 1,
            Blight::Recovering => m.recovering += 1,
            Blight::Inactive => m.inactive += 1,
            _ => {}
        }
        for n in 0..4 {
            m.reserves[n] += o.stock[n];
        }
        m.health += o.health;
        if o.blight == Blight::Healthy {
            m.healthy += 1
        }
        if o.blight == Blight::Infected {
            m.infected += 1
        }
        if o.quarantine {
            m.quarantined += 1
        }
    }
    if !data.is_empty() {
        m.health /= data.len() as i64
    }
    for e in edges {
        let (Some(&a), Some(&b)) = (ids.get(&e.a), ids.get(&e.b)) else {
            continue;
        };
        if !e.enabled {
            continue;
        }
        if data[a].quarantine || data[b].quarantine {
            m.blocked_connections += 1;
            continue;
        }
        m.connections += 1;
        let (a, b) = (root(&mut parent, a), root(&mut parent, b));
        parent[a] = b;
    }
    m.components = (0..data.len())
        .filter(|&i| root(&mut parent, i) == i)
        .count();
    m
}
pub struct Simulation {
    pub world: World,
    schedule: Schedule,
}
impl Simulation {
    pub fn new(seed: u64, scenario: Scenario, population: usize, season_length: u64) -> Self {
        let mut rng = Rng(seed);
        let mut world = World::new();
        let mut edges = Vec::new();
        let mut spatial: BTreeMap<_, Vec<_>> = BTreeMap::new();
        let mut initial = [0; 4];
        let mut kinds = Vec::with_capacity(population);
        let width =
            population.isqrt() + usize::from(population.isqrt() * population.isqrt() < population);
        let width = width.max(1);
        for i in 0..population {
            let id = i as u64 + 1;
            let x = (i % width) as i32;
            let y = (i / width) as i32;
            // Meandering root corridors with lateral branches on a cellular soil grid.
            let wave = (y / 2).rem_euclid(24);
            let spine = width as i32 / 2 + if wave < 12 { wave - 6 } else { 18 - wave };
            let distance = (x - spine).abs();
            let branch =
                (y.rem_euclid(18) - distance / 2).abs() <= 1 && distance < width as i32 / 3;
            let roll = rng.next_u64() % 100;
            let kind = if distance <= 1 || branch {
                if distance == 0 && y % 12 == 0 {
                    Kind::RootSystem
                } else {
                    Kind::Root
                }
            } else if roll < 12 {
                Kind::Soil
            } else if roll < 19 {
                Kind::Decomposer
            } else if roll < 23 {
                Kind::Colony
            } else {
                Kind::Hypha
            };
            let cap = capacity(kind);
            let mut stock = [0; 4];
            for n in 0..4 {
                stock[n] = cap[n] * (40 + (rng.next_u64() % 31) as i64) / 100;
                if (scenario == Scenario::Thaw || scenario == Scenario::DrySeason && n == 3)
                    && (scenario == Scenario::DrySeason || n != 0)
                {
                    stock[n] /= 3;
                }
                initial[n] += stock[n];
            }
            let infected = scenario == Scenario::SilentBlight
                && (i == population / 2 || i == population / 2 + 1);
            world.spawn(Organism {
                id,
                kind,
                species: (i % 3) as u8,
                colony: (i / 10 * 10 + 2) as u64,
                x,
                y,
                stock,
                health: 900,
                blight: if infected {
                    Blight::Infected
                } else {
                    Blight::Healthy
                },
                exposure: 0,
                quarantine: false,
                age: 0,
            });
            spatial
                .entry((x.div_euclid(8), y.div_euclid(8)))
                .or_default()
                .push(id);
            let left = i % width != 0;
            let above = i >= width;
            let choose = rng.next_u64() % 100;
            let fractured = scenario == Scenario::FracturedForest && i % 7 == 0;
            if left && (!above || choose < 62) && !fractured {
                edges.push(Edge {
                    a: id - 1,
                    b: id,
                    capacity: 12,
                    enabled: true,
                });
            }
            if above && (!left || choose >= 62) && !fractured {
                edges.push(Edge {
                    a: id - width as u64,
                    b: id,
                    capacity: 8,
                    enabled: true,
                });
            }
            if left && above && choose.is_multiple_of(5) && !fractured {
                edges.push(Edge {
                    a: id - width as u64 - 1,
                    b: id,
                    capacity: 8,
                    enabled: true,
                });
            }
            // Root corridors preferentially connect to nearby root tissue.
            if matches!(kind, Kind::Root | Kind::RootSystem) && !fractured {
                let candidates = [
                    if left { Some(i - 1) } else { None },
                    if above { Some(i - width) } else { None },
                    if left && above {
                        Some(i - width - 1)
                    } else {
                        None
                    },
                ];
                for j in candidates.into_iter().flatten() {
                    if matches!(kinds[j], Kind::Root | Kind::RootSystem) {
                        let a = j as u64 + 1;
                        if !edges.iter().rev().take(4).any(|e| e.a == a && e.b == id) {
                            edges.push(Edge {
                                a,
                                b: id,
                                capacity: 12,
                                enabled: true,
                            });
                        }
                        break;
                    }
                }
            }
            if left && above && choose.is_multiple_of(11) && !fractured {
                let a = id - width as u64;
                if !edges.iter().rev().take(3).any(|e| e.a == a && e.b == id) {
                    edges.push(Edge {
                        a,
                        b: id,
                        capacity: 10,
                        enabled: true,
                    });
                }
            }
            kinds.push(kind);
        }
        if scenario == Scenario::FirstConnections {
            edges.retain(|e| (e.a - 1) % 17 != 0 && (e.b - 1) % 17 != 0);
        }
        edges.sort_unstable_by_key(|e| (e.a, e.b));
        world.insert_resource(State {
            flows: Vec::new(),
            seed,
            initial_population: population,
            rng,
            tick: 0,
            season_length: season_length.max(1),
            scenario,
            next_id: population as u64 + 1,
            edges,
            ledger: Ledger {
                initial,
                ..Default::default()
            },
            pending: Vec::new(),
            recording: Vec::new(),
            metrics: Metrics::default(),
            history: VecDeque::new(),
            events: VecDeque::new(),
            spatial,
        });
        let mut schedule = Schedule::default();
        schedule.set_executor(SingleThreadedExecutor::default());
        schedule.add_systems((apply_actions, advance, grow).chain());
        let mut sim = Self { world, schedule };
        sim.refresh();
        sim
    }
    pub fn organisms(&mut self) -> Vec<Organism> {
        snapshot(&mut self.world)
    }
    pub fn state(&self) -> &State {
        self.world.resource()
    }
    pub fn step(&mut self) {
        self.schedule.run(&mut self.world);
        self.refresh();
    }
    pub fn queue(&mut self, action: Action) {
        let mut s = self.world.resource_mut::<State>();
        let cmd = Command {
            tick: s.tick,
            action,
        };
        s.pending.push(cmd.clone());
        s.recording.push(cmd);
    }
    fn refresh(&mut self) {
        let data = snapshot(&mut self.world);
        let mut s = self.world.resource_mut::<State>();
        let moved = s.metrics.moved;
        let mut metrics = measure(&data, &s.edges, moved);
        metrics.tick = s.tick;
        metrics.season = s.season();
        metrics.hash = hash_bytes(&encode(&data, &s));
        s.metrics = metrics;
        if s.tick.is_multiple_of(20) && s.history.back().is_none_or(|m| m.hash != s.metrics.hash) {
            let m = s.metrics.clone();
            s.history.push_back(m);
            if s.history.len() > 720 {
                s.history.pop_front();
            }
        }
    }
    pub fn conservation_errors(&mut self) -> Stock {
        let data = snapshot(&mut self.world);
        let s = self.state();
        let mut err = [0; 4];
        for n in 0..4 {
            err[n] = data.iter().map(|o| o.stock[n]).sum::<i64>()
                - (s.ledger.initial[n] + s.ledger.produced[n]
                    - s.ledger.consumed[n]
                    - s.ledger.lost[n]);
        }
        err
    }
    pub fn save(&mut self) -> Vec<u8> {
        let data = snapshot(&mut self.world);
        let mut bytes = encode(&data, self.state());
        let checksum = hash_bytes(&bytes);
        bytes.extend(checksum.to_le_bytes());
        bytes
    }
}
fn hash_bytes(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
    })
}
fn put(v: &mut Vec<u8>, x: u64) {
    v.extend(x.to_le_bytes());
}
fn encode(data: &[Organism], s: &State) -> Vec<u8> {
    let mut v = b"MYCELIUM1".to_vec();
    for x in [
        s.seed,
        s.initial_population as u64,
        s.rng.0,
        s.tick,
        s.season_length,
        s.scenario as u64,
        s.next_id,
        data.len() as u64,
    ] {
        put(&mut v, x)
    }
    for o in data {
        for x in [
            o.id,
            o.kind as u64,
            o.species as u64,
            o.colony,
            o.x as i64 as u64,
            o.y as i64 as u64,
            o.health as u64,
            o.blight as u64,
            o.exposure as u64,
            o.quarantine as u64,
            o.age,
        ] {
            put(&mut v, x)
        }
        for n in o.stock {
            put(&mut v, n as u64)
        }
    }
    put(&mut v, s.edges.len() as u64);
    for e in &s.edges {
        for x in [e.a, e.b, e.capacity as u64, e.enabled as u64] {
            put(&mut v, x)
        }
    }
    for stock in [
        s.ledger.initial,
        s.ledger.produced,
        s.ledger.consumed,
        s.ledger.lost,
    ] {
        for n in stock {
            put(&mut v, n as u64)
        }
    }
    for list in [&s.pending, &s.recording] {
        put(&mut v, list.len() as u64);
        for c in list {
            let (tag, a, b) = match c.action {
                Action::Quarantine(a) => (0, a, 0),
                Action::Reopen(a) => (1, a, 0),
                Action::Support(a) => (2, a, 0),
                Action::Connect(a, b) => (3, a, b),
                Action::Disconnect(a, b) => (4, a, b),
            };
            for x in [c.tick, tag, a, b] {
                put(&mut v, x)
            }
        }
    }
    v
}

impl Simulation {
    /// Restore a checksummed version-one save. Derived indexes and telemetry are rebuilt.
    pub fn load(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < 17 || &bytes[..9] != b"MYCELIUM1" {
            return Err("Unknown save version".into());
        }
        let end = bytes.len() - 8;
        let checksum = u64::from_le_bytes(bytes[end..].try_into().map_err(|_| "Invalid checksum")?);
        if hash_bytes(&bytes[..end]) != checksum {
            return Err("Save checksum mismatch".into());
        }
        struct Reader<'a> {
            b: &'a [u8],
            pos: usize,
        }
        impl Reader<'_> {
            fn n(&mut self) -> Result<u64, String> {
                let end = self.pos.checked_add(8).ok_or("Invalid offset")?;
                let x = self.b.get(self.pos..end).ok_or("Truncated save")?;
                self.pos = end;
                Ok(u64::from_le_bytes(
                    x.try_into().map_err(|_| "Invalid number")?,
                ))
            }
            fn count(&mut self) -> Result<usize, String> {
                let n = self.n()?;
                if n > 1_000_000 {
                    Err("Excessive count".into())
                } else {
                    Ok(n as usize)
                }
            }
            fn stock(&mut self) -> Result<Stock, String> {
                let mut a = [0; 4];
                for x in &mut a {
                    *x = self.n()? as i64;
                    if *x < 0 {
                        return Err("Negative stock".into());
                    }
                }
                Ok(a)
            }
            fn commands(&mut self) -> Result<Vec<Command>, String> {
                let count = self.count()?;
                let mut out = Vec::new();
                for _ in 0..count {
                    let tick = self.n()?;
                    let tag = self.n()?;
                    let a = self.n()?;
                    let b = self.n()?;
                    let action = match tag {
                        0 => Action::Quarantine(a),
                        1 => Action::Reopen(a),
                        2 => Action::Support(a),
                        3 => Action::Connect(a, b),
                        4 => Action::Disconnect(a, b),
                        _ => return Err("Invalid command".into()),
                    };
                    out.push(Command { tick, action });
                }
                Ok(out)
            }
        }
        let mut r = Reader {
            b: &bytes[..end],
            pos: 9,
        };
        let seed = r.n()?;
        let initial_population = r.count()?;
        let rng = Rng(r.n()?);
        let tick = r.n()?;
        let season_length = r.n()?;
        if season_length == 0 || season_length > u64::MAX / 4 {
            return Err("Invalid season length".into());
        }
        let scenario = *Scenario::ALL
            .get(r.n()? as usize)
            .ok_or("Invalid scenario")?;
        let next_id = r.n()?;
        let count = r.count()?;
        let mut world = World::new();
        let mut spatial: BTreeMap<_, Vec<_>> = BTreeMap::new();
        let mut ids = BTreeMap::new();
        let kinds = [
            Kind::Root,
            Kind::Hypha,
            Kind::Colony,
            Kind::RootSystem,
            Kind::Decomposer,
            Kind::Soil,
        ];
        let states = [
            Blight::Healthy,
            Blight::Exposed,
            Blight::Infected,
            Blight::Recovering,
            Blight::Inactive,
        ];
        for i in 0..count {
            let id = r.n()?;
            if id != i as u64 + 1 {
                return Err("Non-contiguous organism IDs".into());
            }
            let kind = *kinds.get(r.n()? as usize).ok_or("Invalid kind")?;
            let species = r.n()? as u8;
            let colony = r.n()?;
            let x = r.n()? as i32;
            let y = r.n()? as i32;
            let health = r.n()? as i64;
            let blight = *states.get(r.n()? as usize).ok_or("Invalid blight")?;
            let exposure = r.n()? as u16;
            let quarantine = r.n()? != 0;
            let age = r.n()?;
            let stock = r.stock()?;
            if id == 0
                || id >= next_id
                || ids.insert(id, ()).is_some()
                || !(0..=1000).contains(&health)
                || (0..4).any(|n| stock[n] > capacity(kind)[n])
            {
                return Err("Invalid organism".into());
            }
            world.spawn(Organism {
                id,
                kind,
                species,
                colony,
                x,
                y,
                health,
                blight,
                exposure,
                quarantine,
                age,
                stock,
            });
            spatial
                .entry((x.div_euclid(8), y.div_euclid(8)))
                .or_default()
                .push(id);
        }
        if initial_population > count || next_id != count as u64 + 1 {
            return Err("Invalid population metadata".into());
        }
        let count = r.count()?;
        let mut edges = Vec::new();
        for _ in 0..count {
            let a = r.n()?;
            let b = r.n()?;
            let capacity = r.n()? as i64;
            let enabled = r.n()? != 0;
            if a >= b || !ids.contains_key(&a) || !ids.contains_key(&b) || capacity <= 0 {
                return Err("Invalid edge".into());
            }
            edges.push(Edge {
                a,
                b,
                capacity,
                enabled,
            });
        }
        let ledger = Ledger {
            initial: r.stock()?,
            produced: r.stock()?,
            consumed: r.stock()?,
            lost: r.stock()?,
        };
        let pending = r.commands()?;
        let recording = r.commands()?;
        if r.pos != end {
            return Err("Unexpected trailing data".into());
        }
        world.insert_resource(State {
            flows: Vec::new(),
            seed,
            initial_population,
            rng,
            tick,
            season_length,
            scenario,
            next_id,
            edges,
            ledger,
            pending,
            recording,
            metrics: Metrics::default(),
            history: VecDeque::new(),
            events: VecDeque::new(),
            spatial,
        });
        let mut schedule = Schedule::default();
        schedule.set_executor(SingleThreadedExecutor::default());
        schedule.add_systems((apply_actions, advance, grow).chain());
        let mut sim = Self { world, schedule };
        sim.refresh();
        if sim.conservation_errors() != [0; 4] {
            return Err("Conservation mismatch".into());
        }
        Ok(sim)
    }
}

impl Simulation {
    /// Recreate the trajectory from its initial configuration and recorded interventions.
    pub fn replay(&self) -> Self {
        let state = self.state();
        let mut replay = Self::new(
            state.seed,
            state.scenario,
            state.initial_population,
            state.season_length,
        );
        let mut commands = state.recording.iter().peekable();
        while replay.state().tick < state.tick {
            while commands
                .peek()
                .is_some_and(|c| c.tick == replay.state().tick)
            {
                if let Some(c) = commands.next() {
                    replay.queue(c.action.clone());
                }
            }
            replay.step();
        }
        for c in commands {
            replay.queue(c.action.clone());
        }
        replay
    }
    pub fn report_json(&mut self) -> String {
        let errors = self.conservation_errors();
        let s = self.state();
        let m = &s.metrics;
        format!(
            "{{\n  \"seed\": {}, \"scenario\": \"{}\", \"tick\": {}, \"year\": {}, \"hash\": \"{:016x}\",\n  \"population\": {}, \"health_per_mille\": {}, \"infected\": {}, \"components\": {}, \"connections\": {},\n  \"reserves\": {:?}, \"produced\": {:?}, \"consumed\": {:?}, \"lost\": {:?}, \"conservation_errors\": {:?}\n}}\n",
            s.seed,
            s.scenario.name(),
            s.tick,
            s.year(),
            m.hash,
            m.population,
            m.health,
            m.infected,
            m.components,
            m.connections,
            m.reserves,
            s.ledger.produced,
            s.ledger.consumed,
            s.ledger.lost,
            errors
        )
    }
    pub fn report_csv(&self) -> String {
        let s = self.state();
        let m = &s.metrics;
        format!(
            "tick,population,health_per_mille,infected,components,connections,carbon,nitrogen,phosphorus,water\n{},{},{},{},{},{},{},{},{},{}\n",
            s.tick,
            m.population,
            m.health,
            m.infected,
            m.components,
            m.connections,
            m.reserves[0],
            m.reserves[1],
            m.reserves[2],
            m.reserves[3]
        )
    }
}

/// Identify active connections whose removal would split a connected component.
/// Iterative depth-first traversal avoids recursion limits in large networks.
pub fn bridges(data: &[Organism], edges: &[Edge]) -> std::collections::BTreeSet<(u64, u64)> {
    let ids: BTreeMap<_, _> = data.iter().enumerate().map(|(i, o)| (o.id, i)).collect();
    let mut adjacency = vec![Vec::new(); data.len()];
    for e in edges {
        let (Some(&a), Some(&b)) = (ids.get(&e.a), ids.get(&e.b)) else {
            continue;
        };
        if e.enabled && !data[a].quarantine && !data[b].quarantine {
            adjacency[a].push(b);
            adjacency[b].push(a);
        }
    }
    let mut discovery = vec![0; data.len()];
    let mut low = vec![0; data.len()];
    let mut parent = vec![usize::MAX; data.len()];
    let mut clock = 0;
    let mut result = std::collections::BTreeSet::new();
    for root in 0..data.len() {
        if discovery[root] != 0 {
            continue;
        }
        clock += 1;
        discovery[root] = clock;
        low[root] = clock;
        let mut stack = vec![(root, 0)];
        while let Some((node, next)) = stack.last_mut() {
            let node = *node;
            if *next < adjacency[node].len() {
                let neighbor = adjacency[node][*next];
                *next += 1;
                if neighbor == parent[node] {
                    continue;
                }
                if discovery[neighbor] == 0 {
                    parent[neighbor] = node;
                    clock += 1;
                    discovery[neighbor] = clock;
                    low[neighbor] = clock;
                    stack.push((neighbor, 0));
                } else {
                    low[node] = low[node].min(discovery[neighbor]);
                }
            } else {
                stack.pop();
                let p = parent[node];
                if p != usize::MAX {
                    if low[node] > discovery[p] {
                        let (a, b) = (data[node].id, data[p].id);
                        result.insert((a.min(b), a.max(b)));
                    }
                    low[p] = low[p].min(low[node]);
                }
            }
        }
    }
    result
}

pub fn requirements(kind: Kind, season: usize) -> Stock {
    demand(kind, season)
}

impl Simulation {
    /// Rebuild a historical point. Commands at and after that point are discarded.
    pub fn replay_until(&self, target: u64) -> Self {
        let state = self.state();
        let target = target.min(state.tick);
        let mut replay = Self::new(
            state.seed,
            state.scenario,
            state.initial_population,
            state.season_length,
        );
        let mut commands = state
            .recording
            .iter()
            .filter(|c| c.tick < target)
            .peekable();
        while replay.state().tick < target {
            while commands
                .peek()
                .is_some_and(|c| c.tick == replay.state().tick)
            {
                if let Some(c) = commands.next() {
                    replay.queue(c.action.clone());
                }
            }
            replay.step();
        }
        replay
    }
}
