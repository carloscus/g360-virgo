use g360_virgo::desktops::{fake::FakeOs, Desktops, Os, WindowInfo};

#[test]
fn d1_refresh_removes_dead_windows_without_skipping_live_ones() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10, 20, 30];
    fake.dead = vec![20];
    fake.visible = vec![10, 20, 30];

    let mut desktops = Desktops::new(fake);
    desktops.refresh();

    let windows = desktops.windows_of(0);
    assert!(!windows.contains(&20));
    assert!(windows.contains(&10));
    assert!(windows.contains(&30));
}

#[test]
fn d2_refresh_adds_only_new_windows_without_duplicates() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10, 20];
    fake.visible = vec![10, 20];

    let mut desktops = Desktops::new(fake);
    desktops.refresh();
    assert_eq!(desktops.windows_of(0).len(), 2);
    assert!(desktops.windows_of(0).contains(&10));
    assert!(desktops.windows_of(0).contains(&20));

    desktops.refresh();
    assert_eq!(desktops.windows_of(0).len(), 2);
    assert!(desktops.windows_of(0).contains(&10));
    assert!(desktops.windows_of(0).contains(&20));
}

#[test]
fn d3_pinned_window_is_visible_on_every_desktop_and_never_hidden() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10];
    fake.visible = vec![10];
    fake.foreground = Some(10);

    let mut desktops = Desktops::new(fake);
    desktops.toggle_pin_active();
    assert!(desktops.is_pinned(10));

    desktops.go_to(2);
    assert!(desktops.visible_on(2).any(|hwnd| hwnd == 10));

    let fake = desktops.os_mut();
    assert!(!fake.shown.iter().any(|(hwnd, show)| *hwnd == 10 && !*show));
}

#[test]
fn d4_switching_desktop_hides_old_shows_new_and_updates_state() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10];
    fake.visible = vec![10];

    let mut desktops = Desktops::new(fake);
    desktops.refresh();
    desktops.go_to(1);

    assert_eq!(desktops.current(), 1);
    assert_eq!(desktops.os_mut().tray_number, 2);

    let fake = desktops.os_mut();
    assert!(fake.shown.iter().any(|(hwnd, show)| *hwnd == 10 && !*show));
    assert!(!fake.shown.iter().any(|(hwnd, show)| *hwnd == 10 && *show));
    assert!(desktops.windows_of(0).contains(&10));
}

#[test]
fn d5_current_or_out_of_range_desktop_is_observable_noop() {
    let fake = FakeOs::new();
    let mut desktops = Desktops::new(fake);

    desktops.go_to(0);
    assert!(desktops.os_mut().shown.is_empty());
    assert_eq!(desktops.os_mut().tray_number, 0);

    desktops.go_to(99);
    assert!(desktops.os_mut().shown.is_empty());
    assert_eq!(desktops.os_mut().tray_number, 0);
    assert_eq!(desktops.current(), 0);
}

#[test]
fn d6_move_active_to_does_nothing_for_invalid_foreground() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10];
    fake.visible = vec![10];
    fake.invalid = vec![99];
    fake.foreground = Some(99);
    let mut desktops = Desktops::new(fake);

    desktops.move_active_to(2);
    assert_eq!(desktops.windows_of(0), &[10]);
    assert!(desktops.windows_of(2).is_empty());
    assert!(!desktops.os_mut().shown.iter().any(|(hwnd, _)| *hwnd == 99));

    desktops.os_mut().foreground = None;
    desktops.move_active_to(2);
    assert_eq!(desktops.windows_of(0), &[10]);
    assert!(desktops.windows_of(2).is_empty());
    assert!(!desktops.os_mut().shown.iter().any(|(hwnd, _)| *hwnd == 99));
}

#[test]
fn d7_previous_and_next_wrap_around_and_respect_pause() {
    let fake = FakeOs::new();
    let mut desktops = Desktops::new(fake);

    desktops.go_prev();
    assert_eq!(desktops.current(), 3);

    desktops.go_next();
    assert_eq!(desktops.current(), 0);
    assert_eq!(desktops.current(), 0);

    desktops.go_next();
    assert_eq!(desktops.current(), 1);

    desktops.set_paused(true);
    desktops.go_next();
    desktops.go_prev();
    assert_eq!(desktops.current(), 1);
}

#[test]
fn fake_os_contract_supports_the_desktop_suite() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10];
    fake.visible = vec![10];

    let info: WindowInfo = fake.window_info(10).expect("window info should exist");
    assert_eq!(info.style, 0x1000_0000);
    assert_eq!(info.ex_style, 0);
    assert!(info.visible);

    let mut windows = Vec::new();
    fake.enum_top_level_windows(&mut windows);
    assert_eq!(windows, vec![10]);

    assert!(fake.is_window_alive(10));
    assert!(fake.is_window_visible(10));
    assert_eq!(fake.foreground_window(), None);
}
