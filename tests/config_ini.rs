use g360_virgo::config::{defaults, resolve};

#[test]
fn b1_valid_ini_overrides_one_hotkey_and_preserves_other_defaults() {
    let clean = resolve("[hotkeys]\nswitch_2 = alt+2\n");
    let defaults = defaults();

    assert_eq!(clean.hotkeys.get("switch_2"), Some(&"alt+2".to_string()));
    assert_eq!(
        clean.hotkeys.get("switch_1"),
        defaults.hotkeys.get("switch_1")
    );
    assert_eq!(
        clean.hotkeys.get("switch_3"),
        defaults.hotkeys.get("switch_3")
    );
    assert_eq!(
        clean.hotkeys.get("switch_4"),
        defaults.hotkeys.get("switch_4")
    );
}

#[test]
fn b2_empty_ini_resolves_exactly_to_defaults() {
    assert_eq!(resolve(""), defaults());
}

#[test]
fn b3_malformed_lines_are_ignored_without_panic() {
    let text = concat!(
        "[hotkeys]\n",
        "linea sin igual\n",
        "[seccion_desconocida]\n",
        "switch_2 = invalido\n",
        "switch_3 =\n",
    );

    let resolved = resolve(text);
    assert_eq!(resolved, defaults());
}

#[test]
fn b4_unknown_key_is_ignored_and_defaults_remain_intact() {
    let resolved = resolve("[hotkeys]\nfoo=bar\n");
    let defaults = defaults();

    assert_eq!(
        resolved.hotkeys.get("switch_1"),
        defaults.hotkeys.get("switch_1")
    );
    assert_eq!(
        resolved.hotkeys.get("switch_2"),
        defaults.hotkeys.get("switch_2")
    );
    assert_eq!(
        resolved.hotkeys.get("switch_3"),
        defaults.hotkeys.get("switch_3")
    );
    assert_eq!(
        resolved.hotkeys.get("switch_4"),
        defaults.hotkeys.get("switch_4")
    );
}

#[test]
fn b5_crlf_bom_spaces_and_comments_match_clean_ini() {
    let clean = resolve("[hotkeys]\nswitch_2 = alt+2\n");
    let decorated = resolve(concat!(
        "\u{feff}[hotkeys]\r\n",
        "; comentario con punto y coma\r\n",
        "# comentario con almohadilla\r\n",
        "switch_2   =   alt+2   \r\n",
    ));

    assert_eq!(decorated, clean);
}
