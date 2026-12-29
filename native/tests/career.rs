use snowstrike::{
    career::{Career, Prize, cost, price},
    throws::Kind,
    training::SPECIAL,
    weapons::Gun,
};

#[test]
fn jobs_pay_once_per_period_and_roll_over_at_monday() {
    let mut profile = Career::default();
    // Day zero is Thursday. The following Monday is day four.
    assert_eq!(profile.finish(0, 14, false), 15);
    assert_eq!(profile.progress, [1, 0, 14, 1, 0, 14]);
    assert_eq!(profile.finish(0, 1, true), 30);
    assert_eq!(profile.progress, [1, 1, 15, 2, 1, 15]);
    assert_eq!(profile.finish(0, 2, true), 0);
    assert_eq!((profile.cases, profile.fahrenheit, profile.ice), (3, 45, 5));
    assert!(profile.recipes.contains(&Kind::Lemon));
    assert!(!profile.refresh(0));
    assert!(profile.refresh(1));
    assert_eq!(profile.progress, [0, 0, 0, 3, 2, 17]);
    assert_eq!(profile.finish(1, u16::MAX, true), 105);
    assert_eq!(profile.finish(1, 0, true), 60);
    assert_eq!(profile.finish(1, 0, true), 0);
    assert_eq!(profile.finish(1, 0, false), 60);
    assert_eq!(profile.progress, [1, 1, 15, 7, 4, 50]);
    assert_eq!(
        (profile.cases, profile.fahrenheit, profile.ice),
        (7, 270, 24)
    );
    assert_eq!(
        profile.recipes,
        [Kind::Ice, Kind::Lemon, Kind::Smoke, Kind::Frost]
    );
    profile.refresh(3);
    assert_eq!(profile.progress, [0, 0, 0, 7, 4, 50]);
    profile.refresh(4);
    assert_eq!(profile.progress, [0; 6]);
    assert_eq!(profile.cases, 7);
}

#[test]
fn prices_and_crafting_match_catalog_ids_and_never_charge_twice() {
    let mut p = Career::default();
    assert_eq!(
        Gun::ALL.map(price),
        [30, 60, 90, 105, 120, 135, 150, 180, 0]
    );
    assert_eq!(
        SPECIAL.map(|k| cost(k).unwrap()),
        [3, 6, 9, 6, 12, 10, 5, 8, 10]
    );
    assert!(!p.buy(Gun::Guided));
    assert!(!p.buy(Gun::Frost));
    assert!(!p.craft(Kind::Ice));
    p.finish(0, 0, true);
    assert!(p.buy(Gun::Frost));
    assert!(p.craft(Kind::Ice));
    assert_eq!((p.fahrenheit, p.ice), (0, 0));
    p.fahrenheit = 500;
    p.ice = 50;
    assert!(!p.buy(Gun::Frost));
    for kind in [
        Kind::Ice,
        Kind::Healing,
        Kind::Snow,
        Kind::Shard,
        Kind::Lemon,
    ] {
        assert!(!p.craft(kind));
    }
    assert_eq!((p.fahrenheit, p.ice), (500, 50));
}

#[test]
fn exhausted_drops_go_to_ice_and_the_reel_does_not_determine_the_winner() {
    let mut p = Career::default();
    assert_eq!(p.open_case(2), None);
    assert_eq!(p.pool().odds, [3, 7, 25, 65]);
    p.cases = 1000;
    for seed in 0..1000 {
        let before = p.clone();
        let prize = p.open_case(seed).unwrap();
        let (strip, offset) = before.pool().strip::<37>(seed + 123, 32, prize);
        assert!(offset.abs() <= 0.29);
        assert_eq!(strip[32], prize);
        assert_eq!(p.cases, 999 - seed);
        match prize {
            Prize::Weapon(w) => assert!(!before.weapons.contains(&w) && p.weapons.contains(&w)),
            Prize::Recipe(k) => assert!(!before.recipes.contains(&k) && p.recipes.contains(&k)),
            Prize::Ice(n) => assert!((3..=6).contains(&n) && p.ice == before.ice + n),
            Prize::Fahrenheit(n) => {
                assert!((5..=15).contains(&n) && p.fahrenheit == before.fahrenheit + n)
            }
        }
    }
    assert_eq!(p.pool().odds, [0, 0, 25, 75]);
    assert_eq!(p.open_case(5), None);
    p.weapons.clear();
    assert_eq!(p.pool().odds, [3, 0, 25, 72]);
    p.recipes.clear();
    p.crafted = SPECIAL.to_vec();
    assert_eq!(p.pool().odds, [3, 0, 25, 72]);
}

#[test]
fn local_profile_drops_invalid_items_and_preserves_starting_unlocks() {
    let mut p = Career::default();
    p.weapons = vec![Gun::Polar, Gun::Polar];
    p.crafted = vec![Kind::Shard, Kind::Healing, Kind::Smoke, Kind::Smoke];
    p.recipes = vec![Kind::Snow, Kind::Healing, Kind::Stone, Kind::Stone];
    p.progress.fill(999);
    p.normalize();
    assert_eq!(p.weapons, [Gun::Polar, Gun::Guided]);
    assert_eq!(p.crafted, [Kind::Smoke]);
    assert_eq!(p.recipes, [Kind::Ice, Kind::Stone]);
    assert_eq!(p.progress, [1, 1, 15, 7, 4, 50]);
}
