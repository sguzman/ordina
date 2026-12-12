mod review;
use ordina_core::{
    circulation::{
        Circulation, Config as CirculationConfig, Input as CirculationInput, PRODUCER, REGION,
    },
    credit::{Config as CreditConfig, CreditEconomy, Input as CreditInput, LENDER},
    economy::{Action, Command, CommandId, Reject, MILK, RESIDENT, SHOP},
    hamlet::{Config as HamletConfig, Hamlet, Input as HamletInput},
    household::{Config as HouseholdConfig, HouseholdEconomy, Input as HouseholdInput},
    labor::{Config as LaborConfig, Input as LaborInput, Labor, SERVICES},
    media::{inspect, observations, reports, Outlet},
    regional::{bulletins, Config as RegionalConfig, Input as RegionalInput, RegionalEconomy},
    supply::{Failure, Genesis, Input, Kind, Supply},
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
    if args.first().is_some_and(|s| s == "integrated-review") {
        return integrated_review(&args);
    }
    if args.first().is_some_and(|s| s == "circulation-scenario") {
        return circulation_scenario(&args);
    }
    if args.first().is_some_and(|s| s == "labor-scenario") {
        return labor_scenario(&args);
    }
    if args.first().is_some_and(|s| s == "household-scenario") {
        return household_scenario(&args);
    }
    if args.first().is_some_and(|s| s == "credit-scenario") {
        return credit_scenario(&args);
    }
    if args.first().is_some_and(|s| s == "regional-scenario") {
        return regional_scenario(&args);
    }
    if args.first().is_some_and(|s| s == "economic-review") {
        return review::run(&args);
    }
    if args.as_slice() == ["--help"] {
        println!("{USAGE}\n{ECON_USAGE}\nusage: ordina milk-scenario normal|shock\nusage: ordina hamlet-scenario normal|shock DAYS\nusage: ordina news-scenario normal|shock HOURS [--inspect EVENT_ID]\nusage: ordina integrated-review SEED normal|shock [--save-checkpoint PATH]\nusage: ordina circulation-scenario normal|shock DAYS\nusage: ordina labor-scenario normal|shock DAYS\nusage: ordina household-scenario normal|shock|player DAYS\nusage: ordina credit-scenario normal|credit|constrained DAYS\nusage: ordina regional-scenario normal|supply|demand|credit-open|credit-closed DAYS\nusage: ordina economic-review");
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

fn review_buy(
    h: &mut Hamlet,
    quantity: u64,
    label: &str,
    expected: Option<Failure>,
) -> Result<(), Box<dyn Error>> {
    let cash = h.economy().cash(RESIDENT).unwrap();
    let stock = h.economy().stock(RESIDENT, MILK).unwrap();
    let quote = h.quote();
    let first = h.events().len();
    h.apply(HamletInput::PlayerBuy(quantity))?;
    let event = h.events()[first];
    match expected {
        Some(reason) => {
            assert!(
                matches!(event.kind, Kind::Rejected { reason: actual, .. } if actual == reason)
            );
            assert_eq!(h.economy().cash(RESIDENT), Some(cash));
            assert_eq!(h.economy().stock(RESIDENT, MILK), Some(stock));
        }
        None => {
            assert!(
                matches!(event.kind, Kind::Purchase { quantity: actual, .. } if actual == quantity)
            );
            assert_eq!(h.economy().cash(RESIDENT), Some(cash - quote * quantity));
            assert_eq!(h.economy().stock(RESIDENT, MILK), Some(stock + quantity));
        }
    }
    println!(
        "attempt={label} tick={} outcome={} evidence={}",
        h.tick(),
        expected.map_or_else(|| "Purchased".to_owned(), |r| format!("{r:?}")),
        event.id
    );
    assert!(h.balanced());
    Ok(())
}

fn integrated_review(args: &[String]) -> Result<(), Box<dyn Error>> {
    let (seed, mode, save) = match args {
        [_, seed, mode] => (seed.parse::<u64>()?, mode, None),
        [_, seed, mode, flag, path] if flag == "--save-checkpoint" => {
            (seed.parse::<u64>()?, mode, Some(Path::new(path)))
        }
        _ => {
            return Err(
                "expected integrated-review SEED normal|shock [--save-checkpoint PATH]".into(),
            )
        }
    };
    let shock = match mode.as_str() {
        "normal" => false,
        "shock" => true,
        _ => return Err("expected normal|shock".into()),
    };
    let mut h = Hamlet::new(HamletConfig {
        seed,
        ..HamletConfig::default()
    })?;
    h.apply(HamletInput::Market {
        wholesale: if shock { 6 } else { 3 },
        delay: if shock { 20 } else { 4 },
    })?;
    println!("review seed={seed} mode={mode}");
    review_buy(&mut h, 1, "closed", Some(Failure::Closed))?;
    h.apply(HamletInput::Advance(12))?;
    println!(
        "checkpoint tick={} stock={} quote={} pending={:?}",
        h.tick(),
        h.economy().stock(SHOP, MILK).unwrap(),
        h.quote(),
        h.pending_due()
    );
    review_buy(
        &mut h,
        1000,
        "cash",
        Some(Failure::Transaction(Reject::InsufficientFunds)),
    )?;
    review_buy(
        &mut h,
        1,
        "noon",
        if shock {
            Some(Failure::Transaction(Reject::InsufficientStock))
        } else {
            None
        },
    )?;
    if shock {
        assert_eq!(h.pending_due(), Some(21));
    }
    let checkpoint = h.snapshot();
    let mut resumed = if let Some(path) = save {
        atomic_save(path, &checkpoint)?;
        Hamlet::restore(&fs::read(path)?)?
    } else {
        Hamlet::restore(&checkpoint)?
    };
    assert_eq!(h, resumed);
    let public = observations(h.events(), h.tick());
    for outlet in [Outlet::LocalRadio, Outlet::MarketBulletin] {
        for report in reports(&public, outlet, h.tick()) {
            println!("{report}");
        }
    }
    for world in [&mut h, &mut resumed] {
        world.apply(HamletInput::Market {
            wholesale: 3,
            delay: 4,
        })?;
        for _ in 0..20 {
            world.apply(HamletInput::Advance(1))?;
            assert!(world.balanced());
        }
    }
    assert_eq!(h, resumed);
    review_buy(&mut h, 1, "recovered", None)?;
    resumed.apply(HamletInput::PlayerBuy(1))?;
    for world in [&mut h, &mut resumed] {
        for _ in 0..88 {
            world.apply(HamletInput::Advance(1))?;
            assert!(world.balanced());
        }
    }
    assert_eq!(h, resumed);
    assert_eq!(h.snapshot(), resumed.snapshot());
    let delivery = h
        .events()
        .iter()
        .find(|e| matches!(e.kind, Kind::Delivery { .. }))
        .ok_or("missing delivery")?;
    let chain = inspect(h.events(), delivery.id)?;
    assert!(chain.iter().any(|e| matches!(e.kind, Kind::Order { .. })));
    assert!(chain.iter().any(|e| matches!(e.kind, Kind::Market { .. })));
    println!(
        "debug_delivery={} tick={} dependency_ids={:?}",
        delivery.id,
        delivery.tick,
        chain.iter().map(|e| e.id).collect::<Vec<_>>()
    );
    let public = observations(h.events(), h.tick());
    let resumed_public = observations(resumed.events(), resumed.tick());
    assert_eq!(public, resumed_public);
    for outlet in [Outlet::LocalRadio, Outlet::MarketBulletin] {
        assert_eq!(
            reports(&public, outlet, h.tick()),
            reports(&resumed_public, outlet, resumed.tick())
        );
    }
    println!("final tick={} consumed={} player_cash={} player_milk={} stock={} quote={} events={} transactions={} cash_total={} remaining_milk={} snapshot_bytes={} balanced={} replay_equal=true", h.tick(), h.consumed(), h.economy().cash(RESIDENT).unwrap(), h.economy().stock(RESIDENT,MILK).unwrap(), h.economy().stock(SHOP,MILK).unwrap(), h.quote(), h.events().len(), h.economy().journal().len(), h.economy().total_cash(), h.economy().total_stock(MILK), h.snapshot().len(), h.balanced());
    Ok(())
}

fn circulation_scenario(args: &[String]) -> Result<(), Box<dyn Error>> {
    let [_, mode, days] = args else {
        return Err("expected circulation-scenario normal|shock DAYS".into());
    };
    let days = days.parse::<u64>()?;
    if !(1..=365).contains(&days) || !matches!(mode.as_str(), "normal" | "shock") {
        return Err("expected normal|shock and 1..365 days".into());
    }
    let mut w = Circulation::new(CirculationConfig::default())?;
    let mut previous = w.stats();
    for day in 1..=days {
        if mode == "shock" && day == 31 {
            w.apply(CirculationInput::SupplyCapacity(0))?;
        }
        if mode == "shock" && day == 61 {
            w.apply(CirculationInput::SupplyCapacity(12))?;
        }
        w.apply(CirculationInput::Advance(1))?;
        assert!(w.balanced());
        if day % 30 == 0 || day == days {
            let s = w.stats();
            println!("day={day} milk={} bread={} unmet_milk={} unmet_bread={} paid_shifts={} missed_wages={} idle_days={} export_revenue={} wholesale_revenue={} producer_cash={} region_cash={} balanced={}", s.consumed[0]-previous.consumed[0],s.consumed[1]-previous.consumed[1],s.unmet[0]-previous.unmet[0],s.unmet[1]-previous.unmet[1],s.paid_shifts-previous.paid_shifts,s.missed_wages-previous.missed_wages,s.idle_days-previous.idle_days,s.export_revenue-previous.export_revenue,s.wholesale_revenue-previous.wholesale_revenue,w.economy().cash(PRODUCER).unwrap(),w.economy().cash(REGION).unwrap(),w.balanced());
            previous = s;
        }
    }
    assert_eq!(Circulation::restore(&w.snapshot())?, w);
    println!(
        "final days={} stats={:?} events={} transactions={} cash_total={} replay_equal=true",
        w.day(),
        w.stats(),
        w.events().len(),
        w.economy().journal().len(),
        w.economy().total_cash()
    );
    Ok(())
}

fn labor_scenario(args: &[String]) -> Result<(), Box<dyn Error>> {
    let [_, mode, days] = args else {
        return Err("expected labor-scenario normal|shock DAYS".into());
    };
    let days = days.parse::<u64>()?;
    if !(1..=365).contains(&days) || !matches!(mode.as_str(), "normal" | "shock") {
        return Err("expected normal|shock and 1..365 days".into());
    }
    let mut w = Labor::new(LaborConfig::default())?;
    let mut prev = w.stats();
    for day in 1..=days {
        if mode == "shock" && day == 31 {
            w.apply(LaborInput::InputPrice(8))?;
        }
        if mode == "shock" && day == 61 {
            w.apply(LaborInput::InputPrice(1))?;
        }
        w.apply(LaborInput::Advance(1))?;
        if day % 30 == 0 || day == days {
            let s = w.stats();
            println!("day={day} producer_shifts={} service_shifts={} jobless={} hires={} layoffs={} switches={} vacancies={} milk={} bread={} services={} unmet_milk={} unmet_bread={} unmet_services={} producer_cash={} service_cash={} wage_due={} wage_paid={} outstanding={} balanced={}",s.shifts[0]-prev.shifts[0],s.shifts[1]-prev.shifts[1],s.jobless_days-prev.jobless_days,s.hires-prev.hires,s.layoffs-prev.layoffs,s.switches-prev.switches,s.vacancies-prev.vacancies,s.consumed[0]-prev.consumed[0],s.consumed[1]-prev.consumed[1],s.consumed[2]-prev.consumed[2],s.unmet[0]-prev.unmet[0],s.unmet[1]-prev.unmet[1],s.unmet[2]-prev.unmet[2],w.economy().cash(PRODUCER).unwrap(),w.economy().cash(SERVICES).unwrap(),s.wage_due-prev.wage_due,s.wage_paid-prev.wage_paid,w.outstanding_wages(),w.balanced());
            prev = s;
        }
    }
    assert_eq!(Labor::restore(&w.snapshot())?, w);
    println!("final days={} stats={:?} jobs={:?} events={} transactions={} cash_total={} replay_equal=true",w.day(),w.stats(),w.jobs(),w.events().len(),w.economy().journal().len(),w.economy().total_cash());
    Ok(())
}

fn household_scenario(args: &[String]) -> Result<(), Box<dyn Error>> {
    let [_, mode, days] = args else {
        return Err("expected household-scenario normal|shock|player DAYS".into());
    };
    let days = days.parse::<u64>()?;
    if !(1..=365).contains(&days) || !matches!(mode.as_str(), "normal" | "shock" | "player") {
        return Err("expected normal|shock|player and 1..365 days".into());
    }
    let mut w = HouseholdEconomy::new(HouseholdConfig::default())?;
    if mode == "player" {
        w.apply(HouseholdInput::PlayerOrder {
            commodity: MILK,
            quantity: 3,
        })?;
    }
    for day in 1..=days {
        if mode == "shock" && day == 31 {
            w.apply(HouseholdInput::InputPrice(8))?;
        }
        if mode == "shock" && day == 61 {
            w.apply(HouseholdInput::InputPrice(1))?;
        }
        w.apply(HouseholdInput::Advance(1))?;
        if day % 30 == 0 || day == days {
            for (i, &account) in ordina_core::circulation::HOUSEHOLDS.iter().enumerate() {
                let s = w.household_stats()[i];
                println!("day={day} household={} cash={} income={} food={} unmet_food={} substitutions={} services={} bills_due={:?} bills_paid={:?} arrears={:?}",account.0,w.economy().cash(account).unwrap(),s.income,s.food_servings,s.unmet_food,s.substitutions,s.service_units,s.bills_due,s.bills_paid,w.bills()[i]);
            }
            println!(
                "day={day} jobless={} producer_cash={} player_cash={} player_milk={} balanced={}",
                w.stats().jobless_days,
                w.economy().cash(PRODUCER).unwrap(),
                w.economy().cash(RESIDENT).unwrap(),
                w.economy().stock(RESIDENT, MILK).unwrap(),
                w.balanced()
            );
        }
    }
    assert_eq!(HouseholdEconomy::restore(&w.snapshot())?, w);
    println!(
        "final days={} stats={:?} cash_total={} events={} replay_equal=true",
        w.day(),
        w.stats(),
        w.economy().total_cash(),
        w.events().len()
    );
    Ok(())
}

fn credit_scenario(args: &[String]) -> Result<(), Box<dyn Error>> {
    let [_, mode, days] = args else {
        return Err("expected credit-scenario normal|credit|constrained DAYS".into());
    };
    let days = days.parse::<u64>()?;
    if !(1..=365).contains(&days) || !matches!(mode.as_str(), "normal" | "credit" | "constrained") {
        return Err("expected normal|credit|constrained and 1..365 days".into());
    }
    let mut config = CreditConfig::default();
    if mode == "constrained" {
        config.credit_limit = 0;
    }
    let mut w = CreditEconomy::new(config)?;
    for day in 1..=days {
        if mode != "normal" && day == 31 {
            w.apply(CreditInput::InputPrice(8))?;
        }
        if mode != "normal" && day == 61 {
            w.apply(CreditInput::InputPrice(1))?;
        }
        w.apply(CreditInput::Advance(1))?;
        if day % 30 == 0 || day == days {
            let s = w.stats();
            let c = w.credit_stats();
            let l = w.loan();
            println!("day={day} producer_shifts={} jobless={} wages={} food={} unmet_food={} producer_cash={} net_financial={} lender_cash={} originated={} principal={} interest={} principal_paid={} interest_paid={} missed={} defaults={} denied={} prices={:?} targets={:?} shop_stock=[{}, {}] balanced={}",s.shifts[0],s.jobless_days,s.wage_paid,s.consumed[0]+s.consumed[1],s.unmet[0]+s.unmet[1],w.economy().cash(PRODUCER).unwrap(),w.producer_net_financial_position(),w.economy().cash(LENDER).unwrap(),c.originated,l.principal,l.interest,c.principal_paid,c.interest_paid,c.missed,c.defaults,c.denied,w.prices(),w.targets(),w.economy().stock(SHOP,MILK).unwrap(),w.economy().stock(SHOP,ordina_core::circulation::BREAD).unwrap(),w.balanced());
            for (i, &account) in ordina_core::circulation::HOUSEHOLDS.iter().enumerate() {
                let s = w.household_stats()[i];
                println!("credit_household day={day} id={} cash={} income={} food={} unmet={} arrears={:?}",account.0,w.economy().cash(account).unwrap(),s.income,s.food_servings,s.unmet_food,w.bills()[i]);
            }
        }
    }
    assert_eq!(CreditEconomy::restore(&w.snapshot())?, w);
    println!(
        "credit_final days={} stats={:?} loan={:?} credit={:?} cash_total={} replay_equal=true",
        w.day(),
        w.stats(),
        w.loan(),
        w.credit_stats(),
        w.economy().total_cash()
    );
    Ok(())
}

fn regional_scenario(args: &[String]) -> Result<(), Box<dyn Error>> {
    let [_, mode, days] = args else {
        return Err("expected regional-scenario MODE DAYS".into());
    };
    let days = days.parse::<u64>()?;
    if !(1..=365).contains(&days)
        || !matches!(
            mode.as_str(),
            "normal" | "supply" | "demand" | "credit-open" | "credit-closed"
        )
    {
        return Err("invalid regional mode or horizon".into());
    }
    let mut w = RegionalEconomy::new(RegionalConfig::default())?;
    for day in 1..=days {
        if day == 31 {
            match mode.as_str() {
                "supply" => w.apply(RegionalInput::SupplyCapacity(0))?,
                "demand" => w.apply(RegionalInput::ExportDemand {
                    goods: 0,
                    services: 0,
                })?,
                "credit-open" | "credit-closed" => {
                    if mode == "credit-closed" {
                        w.apply(RegionalInput::CreditAccess(false))?;
                    }
                    w.apply(RegionalInput::InputPrice(8))?;
                }
                _ => {}
            }
        }
        if day == 61 {
            match mode.as_str() {
                "supply" => w.apply(RegionalInput::SupplyCapacity(12))?,
                "demand" => w.apply(RegionalInput::ExportDemand {
                    goods: 3,
                    services: 6,
                })?,
                "credit-open" | "credit-closed" => {
                    w.apply(RegionalInput::InputPrice(1))?;
                    w.apply(RegionalInput::CreditAccess(true))?;
                }
                _ => {}
            }
        }
        w.apply(RegionalInput::Advance(1))?;
        if day % 30 == 0 || day == days {
            let s = w.stats();
            let r = w.regional_stats();
            let c = w.credit_stats();
            println!("regional day={day} imports={} requested={:?} exports={:?} unfulfilled={:?} region_cash={} region_received={} region_spent={} raw_stock={} producer_shifts={} service_shifts={} jobless={} food={} unmet_food={} wages={} producer_cash={} net_financial={} credit={} defaults={} loan={} prices={:?} balanced={}",s.imported,r.requested,s.exported,r.unfulfilled,w.economy().cash(REGION).unwrap(),r.cash_received,r.cash_spent,w.economy().stock(REGION,ordina_core::circulation::INPUT).unwrap(),s.shifts[0],s.shifts[1],s.jobless_days,s.consumed[0]+s.consumed[1],s.unmet[0]+s.unmet[1],s.wage_paid,w.economy().cash(PRODUCER).unwrap(),w.producer_net_financial_position(),c.originated,c.defaults,w.loan().principal,w.prices(),w.balanced());
            let reports = bulletins(w.events(), day);
            println!(
                "public_market {:?}",
                reports.last().expect("daily publication")
            );
        }
    }
    assert_eq!(RegionalEconomy::restore(&w.snapshot())?, w);
    println!("regional_final days={} stats={:?} boundary={:?} credit={:?} cash_total={} events={} replay_equal=true",w.day(),w.stats(),w.regional_stats(),w.credit_stats(),w.economy().total_cash(),w.events().len());
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("ordina: {e}");
        std::process::exit(1);
    }
}
