use ordina_core::{
    economy::{Action, Command, CommandId, MILK, RESIDENT, SHOP},
    hamlet::{Config as HamletConfig, Hamlet, Input as HamletInput},
    media::{inspect, observations, reports, Outlet},
    supply::{Genesis, Input, Supply},
    world::World,
    Kernel,
};
use std::error::Error;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

const USAGE: &str =
    "usage: ordina run SEED TICKS [--save PATH] | ordina resume PATH TICKS [--save PATH]";

fn atomic_save(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
    let parent = parent.unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing file name"))?;
    for attempt in 0..100 {
        let temp = parent.join(format!(
            ".{}.{}.{}.tmp",
            name.to_string_lossy(),
            std::process::id(),
            attempt
        ));
        let mut file = match OpenOptions::new().write(true).create_new(true).open(&temp) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };
        let result = file.write_all(bytes).and_then(|()| file.sync_all());
        drop(file);
        let result = result.and_then(|()| fs::rename(&temp, path));
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        return result;
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "unable to create temporary save",
    ))
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args
        .first()
        .is_some_and(|s| s == "economy-new" || s == "economy-buy")
    {
        return economy_run(&args);
    }
    if args.first().is_some_and(|s| s == "milk-scenario") {
        return milk_scenario(&args);
    }
    if args.first().is_some_and(|s| s == "hamlet-scenario") {
        return hamlet_scenario(&args);
    }
    if args.first().is_some_and(|s| s == "news-scenario") {
        return news_scenario(&args);
    }
    if args.as_slice() == ["--help"] {
        println!("{USAGE}\n{ECON_USAGE}\nusage: ordina milk-scenario normal|shock\nusage: ordina hamlet-scenario normal|shock DAYS\nusage: ordina news-scenario normal|shock HOURS [--inspect EVENT_ID]");
        return Ok(());
    }
    let (mut kernel, ticks) = match args.as_slice() {
        [command, input, ticks, ..] if command == "run" => {
            (Kernel::new(input.parse()?), ticks.parse::<u64>()?)
        }
        [command, input, ticks, ..] if command == "resume" => {
            (Kernel::restore(&fs::read(input)?)?, ticks.parse::<u64>()?)
        }
        _ => return Err(USAGE.into()),
    };
    let save = match &args[3..] {
        [] => None,
        [flag, path] if flag == "--save" => Some(Path::new(path)),
        _ => return Err(USAGE.into()),
    };
    kernel.advance(ticks)?;
    if let Some(path) = save {
        atomic_save(path, &kernel.snapshot())?;
    }
    let sample = kernel
        .last_sample()
        .map_or_else(|| "none".to_owned(), |s| format!("{:016x}", s.value));
    println!(
        "seed={} tick={} sample={sample}",
        kernel.seed(),
        kernel.tick()
    );
    Ok(())
}

const ECON_USAGE: &str = "usage: ordina economy-new SEED --save PATH | ordina economy-buy PATH ID QUANTITY UNIT_PRICE --save PATH";

fn economy_run(args: &[String]) -> Result<(), Box<dyn Error>> {
    let (world, save) = match args {
        [cmd, seed, flag, save] if cmd == "economy-new" && flag == "--save" => {
            (World::fixture(seed.parse()?), save)
        }
        [cmd, path, id, quantity, price, flag, save]
            if cmd == "economy-buy" && flag == "--save" =>
        {
            let mut world = World::restore(&fs::read(path)?)?;
            let command = Command {
                id: CommandId(id.parse()?),
                action: Action::Purchase {
                    buyer: RESIDENT,
                    seller: SHOP,
                    commodity: MILK,
                    quantity: quantity.parse()?,
                    unit_price: price.parse()?,
                },
            };
            let outcome = world.apply(command)?;
            println!("outcome={outcome:?}");
            (world, save)
        }
        _ => return Err(ECON_USAGE.into()),
    };
    atomic_save(Path::new(save), &world.snapshot())?;
    let e = world.economy();
    println!(
        "tick={} resident_cash={} shop_cash={} resident_milk={} shop_milk={} transactions={}",
        world.tick(),
        e.cash(RESIDENT).unwrap(),
        e.cash(SHOP).unwrap(),
        e.stock(RESIDENT, MILK).unwrap(),
        e.stock(SHOP, MILK).unwrap(),
        e.journal().len()
    );
    Ok(())
}

fn milk_scenario(args: &[String]) -> Result<(), Box<dyn Error>> {
    let [_, mode] = args else {
        return Err("expected milk-scenario normal|shock".into());
    };
    let mut s = Supply::new(42, Genesis::default());
    match mode.as_str() {
        "normal" => {}
        "shock" => s.apply(Input::Market {
            wholesale: 6,
            delay: 12,
        })?,
        _ => return Err("expected normal|shock".into()),
    }
    for input in [
        Input::Advance(8),
        Input::Buy(1),
        Input::Order(5),
        Input::Advance(4),
    ] {
        s.apply(input)?;
    }
    println!(
        "scenario={mode} tick={} stock={} quote={}",
        s.tick(),
        s.economy().stock(SHOP, MILK).unwrap(),
        s.quote()
    );
    if mode == "shock" {
        s.apply(Input::Market {
            wholesale: 3,
            delay: 4,
        })?;
        s.apply(Input::Advance(8))?;
        println!(
            "recovery tick={} stock={} quote={}",
            s.tick(),
            s.economy().stock(SHOP, MILK).unwrap(),
            s.quote()
        );
    }
    for e in s.events() {
        println!("event={e:?}");
    }
    assert_eq!(Supply::restore(&s.snapshot())?, s);
    Ok(())
}

fn hamlet_scenario(args: &[String]) -> Result<(), Box<dyn Error>> {
    let [_, mode, days] = args else {
        return Err("expected hamlet-scenario normal|shock DAYS".into());
    };
    let days = days.parse::<u64>()?;
    if !(1..=365).contains(&days) {
        return Err("days must be 1..365".into());
    }
    let mut h = Hamlet::new(HamletConfig::default())?;
    match mode.as_str() {
        "normal" => {}
        "shock" => h.apply(HamletInput::Market {
            wholesale: 6,
            delay: 20,
        })?,
        _ => return Err("expected normal|shock".into()),
    }
    for day in 1..=days {
        h.apply(HamletInput::Advance(24))?;
        println!(
            "day={day} consumed={} shop_stock={} quote={} balanced={}",
            h.consumed(),
            h.economy().stock(SHOP, MILK).unwrap(),
            h.quote(),
            h.balanced()
        );
        assert!(h.balanced());
    }
    println!(
        "player_cash={} player_stock={} events={} transactions={}",
        h.economy().cash(RESIDENT).unwrap(),
        h.economy().stock(RESIDENT, MILK).unwrap(),
        h.events().len(),
        h.economy().journal().len()
    );
    assert_eq!(Hamlet::restore(&h.snapshot())?, h);
    Ok(())
}

fn news_scenario(args: &[String]) -> Result<(), Box<dyn Error>> {
    let (mode, hours, root) = match args {
        [_, mode, hours] => (mode, hours, None),
        [_, mode, hours, flag, id] if flag == "--inspect" => {
            (mode, hours, Some(id.parse::<u64>()?))
        }
        _ => return Err("expected news-scenario normal|shock HOURS [--inspect EVENT_ID]".into()),
    };
    let mut h = Hamlet::new(HamletConfig::default())?;
    match mode.as_str() {
        "normal" => {}
        "shock" => h.apply(HamletInput::Market {
            wholesale: 6,
            delay: 20,
        })?,
        _ => return Err("expected normal|shock".into()),
    }
    h.apply(HamletInput::Advance(hours.parse()?))?;
    let public = observations(h.events(), h.tick());
    for outlet in [Outlet::LocalRadio, Outlet::MarketBulletin] {
        for report in reports(&public, outlet, h.tick()) {
            println!("{report}");
        }
    }
    if let Some(root) = root {
        println!("DEBUG ONLY: modeled dependencies for event {root}");
        for event in inspect(h.events(), root)? {
            println!("{event:?}");
        }
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("ordina: {e}");
        std::process::exit(1);
    }
}
