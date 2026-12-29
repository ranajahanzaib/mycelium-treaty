use mycelium_simulation::{Action, Blight, Scenario, Simulation};

fn sim() -> Simulation {
    Simulation::new(12345, Scenario::SilentBlight, 80, 25)
}
#[test]
fn identical_runs_and_replay() {
    let mut a = sim();
    let mut b = sim();
    for tick in 0..500 {
        if tick == 10 {
            a.queue(Action::Quarantine(27));
            b.queue(Action::Quarantine(27));
        }
        if tick == 40 {
            a.queue(Action::Reopen(27));
            b.queue(Action::Reopen(27));
        }
        if tick == 70 {
            a.queue(Action::Support(12));
            b.queue(Action::Support(12));
        }
        a.step();
        b.step();
        assert_eq!(a.state().metrics.hash, b.state().metrics.hash);
        assert_eq!(a.conservation_errors(), [0; 4]);
    }
    let recording = a.state().recording.clone();
    let mut replay = sim();
    for tick in 0..500 {
        for c in recording.iter().filter(|c| c.tick == tick) {
            replay.queue(c.action.clone());
        }
        replay.step();
    }
    assert_eq!(a.save(), replay.save());
}
#[test]
fn save_resume_and_corruption() {
    let mut a = sim();
    for _ in 0..75 {
        a.step()
    }
    a.queue(Action::Quarantine(8));
    let bytes = a.save();
    let mut b = Simulation::load(&bytes).unwrap();
    for _ in 0..200 {
        a.step();
        b.step();
        assert_eq!(a.state().metrics.hash, b.state().metrics.hash);
    }
    let mut corrupt = bytes;
    corrupt[20] ^= 1;
    assert!(Simulation::load(&corrupt).is_err());
}
#[test]
fn seasons_and_scenarios() {
    for scenario in Scenario::ALL {
        let mut s = Simulation::new(3, scenario, 100, 2);
        assert_eq!(s.state().season(), 0);
        for _ in 0..2 {
            s.step()
        }
        assert_eq!(s.state().season(), 1);
        for _ in 0..6 {
            s.step()
        }
        assert_eq!(s.state().year(), 2);
        assert_eq!(s.conservation_errors(), [0; 4]);
        for o in s.organisms() {
            for n in 0..4 {
                assert!((0..=mycelium_simulation::capacity(o.kind)[n]).contains(&o.stock[n]));
            }
        }
    }
}
#[test]
fn quarantine_blocks_edges_and_spread() {
    let mut s = sim();
    let before = s.state().metrics.connections;
    s.queue(Action::Quarantine(27));
    s.step();
    assert!(s.state().metrics.connections < before);
    assert!(
        s.organisms()
            .iter()
            .find(|o| o.id == 27)
            .unwrap()
            .quarantine
    );
    s.queue(Action::Reopen(27));
    s.step();
    assert_eq!(s.state().metrics.connections, before);
    for _ in 0..30 {
        s.step()
    }
    assert!(s.organisms().iter().any(|o| o.blight != Blight::Healthy));
}
#[test]
fn long_duration() {
    let mut a = Simulation::new(9, Scenario::DrySeason, 12, 30);
    let mut b = Simulation::new(9, Scenario::DrySeason, 12, 30);
    for tick in 0..10_000 {
        if tick % 500 == 0 {
            a.queue(Action::Support(3));
            b.queue(Action::Support(3));
        }
        a.step();
        b.step();
        if tick % 100 == 0 {
            assert_eq!(a.conservation_errors(), [0; 4]);
            assert_eq!(a.state().metrics.hash, b.state().metrics.hash);
        }
    }
    assert_eq!(a.save(), b.save());
}
#[test]
fn rng_golden() {
    let mut rng = mycelium_simulation::Rng(0);
    assert_eq!(rng.next_u64(), 0xe220a8397b1dcdaf);
    assert_eq!(rng.next_u64(), 0x6e789e6aa1b965f4);
}
#[test]
fn structural_interventions() {
    let mut s = sim();
    let n = s.state().metrics.connections;
    s.queue(Action::Connect(1, 80));
    s.step();
    assert_eq!(s.state().metrics.connections, n + 1);
    s.queue(Action::Disconnect(1, 80));
    s.step();
    assert_eq!(s.state().metrics.connections, n);
    assert_eq!(s.conservation_errors(), [0; 4]);
}

#[test]
fn replay_api_and_bridges() {
    let mut s = sim();
    s.queue(Action::Disconnect(1, 2));
    for _ in 0..60 {
        s.step();
    }
    s.queue(Action::Quarantine(10));
    let mut replay = s.replay();
    assert_eq!(s.save(), replay.save());
    let organisms = s.organisms();
    let bridges = mycelium_simulation::bridges(&organisms, &s.state().edges);
    assert!(!bridges.is_empty());
    for (a, b) in bridges {
        assert!(s.state().edges.iter().any(|e| e.a == a && e.b == b));
    }
}

#[test]
fn golden_first_connections() {
    let mut s = Simulation::new(42, Scenario::FirstConnections, 1000, 1200);
    for _ in 0..100 {
        s.step();
    }
    assert_eq!(s.state().metrics.hash, 0xf9583087cf3ec07b);
}

#[test]
fn telemetry_accounts_for_states_and_quarantine() {
    let mut s = sim();
    s.queue(Action::Quarantine(27));
    for _ in 0..60 {
        s.step();
    }
    let m = &s.state().metrics;
    assert_eq!(m.species_counts.iter().sum::<usize>(), m.population);
    assert_eq!(
        m.healthy + m.exposed + m.infected + m.recovering + m.inactive,
        m.population
    );
    assert!(m.blocked_connections > 0);
    assert_eq!(m.season, s.state().season());
    assert_eq!(m.tick, s.state().tick);
    assert!(s.state().history.iter().all(|sample| sample.tick % 20 == 0));
}
