use mycelium_simulation::{Scenario, Simulation};
use std::{env, fs, time::Instant};

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let value = |name: &str| {
        args.windows(2)
            .find(|w| w[0] == name)
            .map(|w| w[1].as_str())
    };
    if args.iter().any(|a| a == "--help") {
        println!(
            "mycelium-headless [--seed N] [--ticks N] [--population N] [--season-length N] [--scenario INDEX] [--json FILE] [--csv FILE] [--save FILE] [--replay FILE] [--config FILE] [--export-config FILE]\nScenario indices 0–6 follow the scenario library."
        );
        return Ok(());
    }
    let options = [
        "--seed",
        "--ticks",
        "--population",
        "--season-length",
        "--scenario",
        "--json",
        "--csv",
        "--save",
        "--replay",
        "--config",
        "--export-config",
    ];
    let mut seen = std::collections::BTreeSet::new();
    let (pairs, remainder) = args.as_chunks::<2>();
    for pair in pairs {
        if !options.contains(&pair[0].as_str()) {
            return Err(format!("Unknown option {} (see --help)", pair[0]));
        }
        if !seen.insert(pair[0].as_str()) {
            return Err(format!("Duplicate option {}", pair[0]));
        }
        if pair[1].starts_with("--") {
            return Err(format!("Missing value for {}", pair[0]));
        }
    }
    if let Some(option) = remainder.first() {
        return Err(format!("Missing value for {option}"));
    }
    let mut config = std::collections::BTreeMap::<String, String>::new();
    if let Some(path) = value("--config") {
        let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
        for line in text
            .lines()
            .filter(|line| !line.trim().is_empty() && !line.trim().starts_with('#'))
        {
            let (key, value) = line.split_once('=').ok_or("Invalid configuration line")?;
            if !["seed", "population", "scenario", "season-length"].contains(&key.trim()) {
                return Err(format!("Unknown configuration key {}", key.trim()));
            }
            config.insert(format!("--{}", key.trim()), value.trim().to_owned());
        }
    }
    let number = |name: &str, default: u64| -> Result<u64, String> {
        value(name)
            .or_else(|| config.get(name).map(String::as_str))
            .map_or(Ok(default), |s| {
                s.parse().map_err(|_| format!("Invalid {name}"))
            })
    };
    let seed = number("--seed", 42)?;
    let ticks = number("--ticks", 1000)?;
    let pop = number("--population", 5000)? as usize;
    if !(1..=25000).contains(&pop) {
        return Err("Population must be 1–25000".into());
    }
    let scenario = *Scenario::ALL
        .get(number("--scenario", 0)? as usize)
        .ok_or("Unknown scenario")?;
    let length = number("--season-length", 1200)?;
    if length == 0 || length > u64::MAX / 4 {
        return Err("Invalid season length".into());
    }
    if let Some(path) = value("--export-config") {
        let text = format!(
            "seed={seed}\npopulation={pop}\nscenario={}\nseason-length={length}\n",
            scenario as usize
        );
        fs::write(path, text).map_err(|e| e.to_string())?;
    }
    let mut sim = if let Some(path) = value("--replay") {
        let saved = Simulation::load(&fs::read(path).map_err(|e| e.to_string())?)?;
        let replay = saved.replay();
        if replay.state().metrics.hash != saved.state().metrics.hash {
            return Err("Replay hash mismatch".into());
        }
        replay
    } else {
        Simulation::new(seed, scenario, pop, length)
    };
    let start = Instant::now();
    for _ in 0..ticks {
        sim.step();
    }
    let elapsed = start.elapsed();
    if let Some(path) = value("--json") {
        fs::write(path, sim.report_json()).map_err(|e| e.to_string())?;
    }
    if let Some(path) = value("--csv") {
        fs::write(path, sim.report_csv()).map_err(|e| e.to_string())?;
    }
    if let Some(path) = value("--save") {
        fs::write(path, sim.save()).map_err(|e| e.to_string())?;
    }
    println!("{}", sim.report_json());
    if ticks > 0 {
        eprintln!(
            "Elapsed {:?}; {:.3} ms/tick",
            elapsed,
            elapsed.as_secs_f64() * 1000. / ticks as f64
        );
    } else {
        eprintln!("No simulation ticks requested.");
    }
    Ok(())
}
