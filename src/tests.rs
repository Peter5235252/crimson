use crate::{app, config, session, theme, util, vt};

#[test]
fn theme_palettes_and_config_roundtrip() {
    let cfg = theme::Config {
        mode: theme::Mode::Light,
        scheme: theme::Scheme::Amethyst,
        shell: theme::Shell::Fish,
        blink: false,
        scrollback: 5000,
        cols: 120,
        rows: 34,
    };
    let text = theme::config_text(cfg);
    assert_eq!(
        text,
        "mode=light\nscheme=amethyst\nshell=fish\nblink=off\nscrollback=5000\ncols=120\nrows=34\n"
    );
    assert_eq!(theme::config_parse(&text), cfg);
    let def = theme::config_parse(
        "mode=blue\nscheme=nope\nshell=invalid\nblink=maybe\nscrollback=5\ncols=999\nrows=1\n",
    );
    assert_eq!(def, theme::Config::default());
    for mode in [theme::Mode::Dark, theme::Mode::Light] {
        for sc in theme::Scheme::ALL {
            let t = theme::theme_for(mode, sc);
            assert!(t.fg.contrast(t.bg) >= 7.0);
            assert!(t.cursor.contrast(t.bg) >= 4.5);
            assert!(t.link_color.contrast(t.bg) >= 4.5);
            assert!(t.ansi[1].contrast(t.bg) >= 4.5);
        }
    }
}

#[test]
fn theme_option_tables() {
    assert_eq!(theme::scrollback_at(theme::scrollback_index(500)), 500);
    assert_eq!(theme::scrollback_at(theme::scrollback_index(5000)), 5000);
    assert_eq!(
        theme::window_index(theme::window_cols(0), theme::window_rows(0)),
        0
    );
    assert_eq!(theme::window_index(120, 34), 2);
    assert_eq!(theme::parse_shell(" Fish "), Some(theme::Shell::Fish));
    assert_eq!(theme::parse_scheme("COBALT"), Some(theme::Scheme::Cobalt));
    assert!(theme::window_name(0).contains("84x29"));
}

#[test]
fn vt_parses_text_sgr_alt_queries_search() {
    let mut term = vt::Terminal::new(5, 20, 20);
    term.feed(b"hello \x1b[1;31mred\x1b[0m\r\nline2\r\n\x1b[38;5;46mgreen\x1b[0m");
    let row0 = term.row_text(term.abs_top());
    assert!(row0.starts_with("hello red"));
    term.feed(b"\x1b[6n\x1b[c\x1b[18t");
    let replies = term.take_replies();
    assert!(!replies.is_empty());
    term.feed(b"\x1b[?1049hALT\x1b[?1049l");
    let row_back = term.row_text(term.abs_top());
    assert!(row_back.starts_with("hello red"));
    for i in 0..8 {
        term.feed(format!("row {} needle\r\n", i).as_bytes());
    }
    assert!(term.scrollback_len() > 0);
    let matches = term.search_all("needle", 10);
    assert!(!matches.is_empty());
    term.scroll_to_abs_row(matches[0].abs_row);
    term.resize(6, 16);
    assert_eq!(term.rows(), 6);
    assert_eq!(term.cols(), 16);
    term.set_scrollback_limit(500);
}

#[test]
fn vt_key_encoding_application_cursor() {
    let mut term = vt::Terminal::new(3, 10, 10);
    assert_eq!(term.encode_key(vt::Key::Up, false, false, false), b"\x1b[A");
    term.feed(b"\x1b[?1h");
    assert_eq!(term.encode_key(vt::Key::Up, false, false, false), b"\x1bOA");
}

#[test]
fn command_buffer_recognizes_open_and_reload() {
    assert_eq!(app::cmd_config_action(b"crimson-config", false), 1);
    assert_eq!(app::cmd_config_action(b"  crimson config  ", false), 1);
    assert_eq!(
        app::cmd_config_action(b"  crimson-config  RELOAD  ", false),
        2
    );
    assert_eq!(app::cmd_config_action(b"crimson config reload", false), 2);
    assert_eq!(
        app::cmd_config_action(b"crimson-config reload extra", false),
        0
    );
    assert_eq!(app::cmd_config_action(b"crimson-config", true), 0);
}

fn tmp_path(suffix: &str) -> String {
    format!("/tmp/crimson-rust-test-{}-{}", util::pid(), suffix)
}

#[test]
fn config_ui_session_saves_and_navigates() {
    let path = tmp_path("cfg");
    let path2 = tmp_path("cfg2");
    util::remove_file(std::path::Path::new(&path));
    util::remove_file(std::path::Path::new(&path2));
    let mut sess = config::CfgSession::new(theme::Config::default(), &path);
    let a1 = sess.key(8, 0, 0);
    assert!((a1 & config::ACT_CHANGED) != 0);
    assert_eq!(sess.config().mode, theme::Mode::Light);
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "mode=light\nscheme=crimson\nshell=auto\nblink=on\nscrollback=2000\ncols=100\nrows=30\n"
    );

    let mut sess2 = config::CfgSession::new(theme::Config::default(), &path2);
    assert_eq!(sess2.key(2, 0, 0), 0);
    let s1 = sess2.key(8, 0, 0);
    assert!((s1 & config::ACT_CHANGED) != 0);
    assert_eq!(sess2.config().shell, theme::Shell::Bash);
    assert_eq!(sess2.key(10, 0, 0), 0);
    let s2 = sess2.key(8, 0, 0);
    assert!((s2 & config::ACT_CHANGED) != 0 && !sess2.config().blink);
    assert_eq!(sess2.key(10, 0, 0), 0);
    let s3 = sess2.key(8, 0, 0);
    assert!((s3 & config::ACT_CHANGED) != 0 && sess2.config().scrollback == 5000);
    assert_eq!(sess2.key(10, 0, 0), 0);
    let s4 = sess2.key(7, 0, 0);
    assert!((s4 & config::ACT_CHANGED) != 0);
    assert_eq!((sess2.config().cols, sess2.config().rows), (84, 29));
    assert_eq!(sess2.key(2, 0, 0), 0);
    let s5 = sess2.key(8, 0, 0);
    assert!((s5 & config::ACT_CHANGED) != 0 && sess2.config().mode == theme::Mode::Light);
    assert_eq!(
        std::fs::read_to_string(&path2).unwrap(),
        "mode=light\nscheme=crimson\nshell=bash\nblink=off\nscrollback=5000\ncols=84\nrows=29\n"
    );
    assert!((sess2.key(1, 0, 0) & config::ACT_CLOSE) != 0);
}

#[test]
fn config_ui_mouse_and_reset() {
    let path = tmp_path("cfg3");
    util::remove_file(std::path::Path::new(&path));
    let mut sess = config::CfgSession::new(theme::Config::default(), &path);
    let act = sess.mouse(8 + 61 + 2, 9, 100, 30);
    assert!((act & config::ACT_CHANGED) != 0);
    assert_eq!(sess.config().scheme, theme::Scheme::Ocean);
    let reset = sess.key(0, b'r' as u32, 0);
    assert!((reset & config::ACT_CHANGED) != 0);
    assert_eq!(sess.config(), theme::Config::default());
}

#[test]
fn session_roundtrip() {
    let s = session::Session::parse("active=1\ntab=/tmp\ntab=/\n");
    assert_eq!(s.active, 1);
    assert_eq!(s.tabs.len(), 2);
    assert_eq!(s.serialize(), "active=1\ntab=/tmp\ntab=/\n");
}

#[test]
fn host_offscreen_vulkan_png_smoke() {
    let Some((mut h, metrics)) = crate::host::Host::new(17) else {
        panic!("font init failed");
    };
    if !h.open_capture(200, 100) {
        panic!("gpu capture init failed");
    }
    let mut cells = vec![0u32; 10 * 4 * 4];
    for i in 0..10 * 4 {
        cells[i * 4] = 'A' as u32;
        cells[i * 4 + 1] = 0xFFFFFF;
    }
    assert!(h.render(&cells, 10, 4, metrics[0], metrics[1], 4, 4, 0, 0xFF0000));
    assert!(h.save_png("/tmp/crimson-rust-smoke.png"));
    h.close();
}
