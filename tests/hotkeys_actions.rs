use g360_virgo::actions::{default_table, find_by_hotkey, find_by_id, merge_with_ini, ActionId};
use g360_virgo::config::Config;
use g360_virgo::desktops::{fake::FakeOs, Desktops};
use g360_virgo::hotkeys::{parse_hotkey, Hotkey, Mods};

#[test]
fn c1_parse_hotkey_returns_exact_modifiers_and_virtual_key() {
    let alt_ctrl_shift_q = parse_hotkey("alt+ctrl+shift+q").expect("atajo valido");
    assert_eq!(
        alt_ctrl_shift_q.mods,
        Mods::ALT | Mods::CONTROL | Mods::SHIFT
    );
    assert_eq!(alt_ctrl_shift_q.vk, 0x51);

    let ctrl_alt_numpad2 = parse_hotkey("ctrl+alt+numpad2").expect("atajo valido");
    assert_eq!(ctrl_alt_numpad2.mods, Mods::CONTROL | Mods::ALT);
    assert_eq!(ctrl_alt_numpad2.vk, 0x62);

    let win_left = parse_hotkey("win+left").expect("atajo valido");
    assert_eq!(win_left.mods, Mods::WIN);
    assert_eq!(win_left.vk, 0x25);
}

#[test]
fn c2_invalid_hotkeys_return_errors() {
    for invalid in ["foo+1", "+", "", "alt+banana"] {
        assert!(
            parse_hotkey(invalid).is_err(),
            "el atajo invalido {invalid:?} deberia devolver Err"
        );
    }
}

#[test]
fn c3_default_table_has_unique_bounded_ids_and_distinct_numeric_actions() {
    let table = default_table();
    let mut ids: Vec<u32> = table.iter().map(|spec| spec.id.as_u32()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), table.len());
    assert!(table.iter().all(|spec| {
        let id = spec.id.as_u32();
        (1..=21).contains(&id)
    }));

    let switch2 = find_by_id(&table, ActionId::Switch2).expect("Switch2 presente");
    let switch2_numpad =
        find_by_id(&table, ActionId::Switch2Numpad).expect("Switch2Numpad presente");
    assert_ne!(switch2.id, switch2_numpad.id);
    assert_eq!(switch2.hotkey.expect("atajo Switch2").vk, 0x32);
    assert_eq!(switch2_numpad.hotkey.expect("atajo Switch2Numpad").vk, 0x62);
}

#[test]
fn c4_failed_hotkey_registration_is_reported_without_stopping_the_app() {
    let mut fake = FakeOs::new();
    fake.failing_hotkeys = vec![ActionId::Switch2.as_u32()];
    let mut desktops = Desktops::new(fake);

    let failed = desktops.register_desktop_hotkeys();

    assert_eq!(failed, vec![ActionId::Switch2]);
    assert!(!desktops
        .os_mut()
        .registered
        .contains(&ActionId::Switch2.as_u32()));
    assert_eq!(desktops.os_mut().registered.len(), 15);
    assert_eq!(desktops.current(), 0);

    desktops.go_next();
    assert_eq!(desktops.current(), 1);

    desktops.set_paused(true);
    desktops.set_paused(false);
    assert!(!desktops.os_mut().notifications.is_empty());
}

#[test]
fn c5_find_by_hotkey_maps_every_default_hotkey_to_its_id() {
    let table = default_table();

    for spec in &table {
        let hotkey = spec.hotkey.expect("cada accion tiene atajo");
        assert_eq!(find_by_hotkey(&table, &hotkey), Some(spec.id));
    }

    let switch2 = find_by_id(&table, ActionId::Switch2).expect("Switch2 presente");
    let switch2_numpad =
        find_by_id(&table, ActionId::Switch2Numpad).expect("Switch2Numpad presente");
    assert_ne!(switch2.hotkey, switch2_numpad.hotkey);
}

#[test]
fn c6_find_by_hotkey_returns_none_for_absent_hotkey() {
    let table = default_table();
    let absent = Hotkey {
        mods: Mods::WIN,
        vk: 0x41,
    };

    assert_eq!(find_by_hotkey(&table, &absent), None);
}

#[test]
fn c7_invalid_ini_hotkey_keeps_default_table_intact() {
    let mut table = default_table();
    let mut config = Config::default();
    config
        .hotkeys
        .insert("switch_2".to_string(), "alt+banana".to_string());

    merge_with_ini(&mut table, &config);

    assert_eq!(table.len(), 21);
    let switch2 = find_by_id(&table, ActionId::Switch2).expect("Switch2 sigue presente");
    assert_eq!(
        switch2.hotkey.expect("atajo por defecto conservado").vk,
        0x32
    );
    assert!(find_by_id(&table, ActionId::Quit).is_some());
}
