//! H07: integrated compatibility matrix; no production policy changes.
use super::*;

fn check_versions(worlds: &[SocialWorld; 6], day: u64, seed: u64) {
    let full = &worlds[5];
    for (i, world) in worlds.iter().enumerate() {
        assert_eq!(world.day(), day);
        assert_eq!(world.economy(), full.economy());
        assert!(world.economy().balanced());
        for (j, resident) in world.residents().iter().enumerate() {
            let id = ResidentId(j as u64 + 1);
            assert_eq!(resident.id, id);
            assert_eq!(resident.household, HOUSEHOLDS[j]);
            assert_eq!(resident.dispositions, full.residents()[j].dispositions);
            if i == 0 {
                assert_eq!(*resident, residents(seed)[j]);
                assert!(world.history(id).is_none());
            } else {
                assert_eq!(*resident, full.residents()[j]);
                assert_eq!(world.history(id), full.history(id));
                let history = world.history(id).unwrap();
                assert_eq!(history.total_days(), day);
                assert_eq!(history.recent().len(), (day as usize).min(MEMORY_DAYS));
            }
            if i >= 2 {
                assert_eq!(world.routine(id), full.routine(id));
                let routine = world.routine(id).unwrap();
                assert_eq!(routine.totals().iter().sum::<u64>(), 24 * day);
                assert_eq!(routine.recent().back().unwrap().hours.total(), 24);
            } else {
                assert!(world.routine(id).is_none());
            }
        }
        if i >= 3 {
            assert_eq!(world.network(), full.network());
        } else {
            assert!(world.network().is_none());
        }
        if i >= 4 {
            assert_eq!(world.beliefs(), full.beliefs());
        } else {
            assert!(world.beliefs().is_none());
        }
        assert_eq!(world.support().is_some(), i == 5);
        assert!(world.resident_economy(ResidentId(0)).is_none());
        assert!(world.history(ResidentId(4)).is_none());
        assert!(world.routine(ResidentId(4)).is_none());
    }
    let network = full.network().unwrap();
    let support = full.support().unwrap();
    let contact_day = network.recent().back().unwrap();
    let support_day = support.recent().back().unwrap();
    let beliefs = full.beliefs().unwrap();
    assert_eq!(support_day.available, contact_day.unused);
    for (i, resident) in full.residents().iter().enumerate() {
        let routine = full.routine(resident.id).unwrap();
        let hours = routine.recent().back().unwrap().hours.social;
        assert_eq!(hours, contact_day.available[i]);
        assert!(contact_day.unused[i] <= hours);
        assert!(support_day.unused[i] <= support_day.available[i]);
        assert!(support_day.available[i] - support_day.unused[i] <= 1);
        assert_eq!(
            routine.totals()[5],
            network.contact_hours()[i]
                + support.helped_hours()[i]
                + support.received_hours()[i]
                + support.unused_hours()[i]
        );
        let store = beliefs.store(resident.id).unwrap();
        assert!(store.entries().len() <= beliefs::BELIEF_CAPACITY);
        assert_eq!(store.counts().observations, day * 2);
    }
    assert_eq!(
        network.contact_hours().iter().sum::<u64>(),
        network.accepted() * 2
    );
    assert_eq!(
        support.helped_hours().iter().sum::<u64>(),
        support.counts().accepted()
    );
    assert_eq!(
        support.received_hours().iter().sum::<u64>(),
        support.counts().accepted()
    );
    assert!(beliefs.store(ResidentId(0)).is_none());
    assert!(network.tie(ResidentId(1), ResidentId(1)).is_none());
    assert!(support.adjustment(ResidentId(4)).is_none());
}

fn check_checkpoint(world: &SocialWorld, version: usize) {
    let snapshot = world.snapshot();
    assert_eq!(&snapshot[..8], format!("ORDSOC{version:02}").as_bytes());
    assert_eq!(&snapshot[PREFIX_LEN..], world.economy().snapshot());
    assert_eq!(SocialWorld::restore(&snapshot).unwrap(), *world);
    let mut invalid = snapshot.clone();
    invalid[0] ^= 1;
    assert!(SocialWorld::restore(&invalid).is_err());
    assert!(SocialWorld::restore(&snapshot[..15]).is_err());
    let mut trailing = snapshot.clone();
    trailing.push(0);
    assert!(SocialWorld::restore(&trailing).is_err());
    let mut rejected = world.clone();
    assert!(rejected.apply(Input::SupplyCapacity(13)).is_err());
    assert!(rejected.apply(Input::Advance(MAX_DAYS + 1)).is_err());
    assert_eq!(rejected, *world);
}

#[test]
fn chunked_all_versions() {
    for version in 1..=6 {
        let config = Config::default();
        let mut chunked = SocialWorld::with_policy(config, 42, version).unwrap();
        let mut daily = chunked.clone();
        chunked.apply(Input::Advance(30)).unwrap();
        for _ in 0..30 {
            daily.apply(Input::Advance(1)).unwrap();
        }
        // Compare physical trajectories, not the possibly different input logs.
        assert_eq!(chunked.economy().events(), daily.economy().events());
        assert_eq!(chunked.economy().stats(), daily.economy().stats());
        assert_eq!(
            chunked.economy().household_stats(),
            daily.economy().household_stats()
        );
        assert_eq!(chunked.residents(), daily.residents());
        assert_eq!(chunked.histories, daily.histories);
        assert_eq!(chunked.routines, daily.routines);
        assert_eq!(chunked.network(), daily.network());
        assert_eq!(chunked.beliefs(), daily.beliefs());
        assert_eq!(chunked.support(), daily.support());
        check_checkpoint(&chunked, usize::from(version));
        check_checkpoint(&daily, usize::from(version));
    }
}

#[test]
fn integrated_social_matrix() {
    for seed in [0, 1, 42] {
        for reserve in [1500, 20_000] {
            for days in [90, 365] {
                for shock in [false, true] {
                    let config = Config {
                        regional_cash: reserve,
                        ..Config::default()
                    };
                    let mut worlds: [SocialWorld; 6] = std::array::from_fn(|i| {
                        SocialWorld::with_policy(config, seed, i as u8 + 1).unwrap()
                    });
                    let mut baseline = RegionalEconomy::with_observability(config).unwrap();
                    let mut peak_stress = [0u8; 3];
                    let mut support_days = 0u64;
                    for day in 1..=days {
                        if shock && (day == 31 || day == 61) {
                            let capacity = if day == 31 { 3 } else { 12 };
                            baseline.apply(Input::SupplyCapacity(capacity)).unwrap();
                            for world in &mut worlds {
                                world.apply(Input::SupplyCapacity(capacity)).unwrap();
                            }
                        }
                        baseline.apply(Input::Advance(1)).unwrap();
                        for world in &mut worlds {
                            world.apply(Input::Advance(1)).unwrap();
                        }
                        assert_eq!(worlds[5].economy(), &baseline);
                        check_versions(&worlds, day, seed);
                        for (peak, resident) in peak_stress.iter_mut().zip(worlds[5].residents()) {
                            *peak = (*peak).max(resident.psychology.stress.get());
                        }
                        let layer = worlds[5].support().unwrap();
                        support_days += u64::from(
                            layer
                                .recent()
                                .back()
                                .unwrap()
                                .after
                                .iter()
                                .any(|a| a.relief > 0 || a.belonging > 0 || a.fatigue > 0),
                        );
                        if day == days / 2 {
                            for (i, world) in worlds.iter_mut().enumerate() {
                                check_checkpoint(world, i + 1);
                                *world = SocialWorld::restore(&world.snapshot()).unwrap();
                            }
                        }
                    }
                    for (i, world) in worlds.iter().enumerate() {
                        check_checkpoint(world, i + 1);
                        let snapshot = world.snapshot();
                        assert_eq!(&snapshot[PREFIX_LEN..], baseline.snapshot());
                        let stats = world.economy().household_stats();
                        let stress = world.residents().map(|r| r.psychology.stress.get());
                        let effective = world
                            .residents()
                            .map(|r| world.effective_psychology(r.id).unwrap().stress.get());
                        let availability = world
                            .residents()
                            .map(|r| world.routine(r.id).map(|history| history.totals()[5]));
                        let contacts = world.network().map(|n| n.accepted());
                        let testimony = world.beliefs().map(|b| {
                            world
                                .residents()
                                .map(|r| b.store(r.id).unwrap().counts().relays)
                        });
                        let assistance = world.support().map(|s| s.counts());
                        let days_adjusted = (i == 5).then_some(support_days);
                        let peak = (i > 0).then_some(peak_stress);
                        println!(
                            "H07_ROW seed={seed} reserve={reserve} days={days} shock={shock} version={} food={:?} unmet={:?} jobless={} stress={stress:?} effective={effective:?} peak={peak:?} social_hours={availability:?} contacts={contacts:?} testimony={testimony:?} support={assistance:?} support_days={days_adjusted:?} snapshot_bytes={} economy_equal=true layers_equal=true replay_equal=true",
                            i + 1,
                            stats.map(|s| s.food_servings),
                            stats.map(|s| s.unmet_food),
                            world.economy().stats().jobless_days,
                            snapshot.len()
                        );
                    }
                }
            }
        }
    }
}
