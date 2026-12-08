use infrastructure::Store;
use std::path::PathBuf;

#[test]
fn path_uses_xdg_data_home_without_username_hardcoding() {
    let data_home = PathBuf::from("/tmp/fwalk-test-data-home");

    let path = Store::resolve_path(Some(&data_home), None).expect("resolve XDG path");

    assert_eq!(path, data_home.join("gbrennon/fwalk.sqlite3"));
}

#[test]
fn path_falls_back_to_home_when_xdg_is_missing() {
    let home = PathBuf::from("/tmp/fwalk-test-home");

    let path = Store::resolve_path(None, Some(&home)).expect("resolve HOME path");

    assert_eq!(path, home.join(".local/share/gbrennon/fwalk.sqlite3"));
}
