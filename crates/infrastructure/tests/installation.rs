use infrastructure::GlobalInstaller;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::Mutex;

static INSTALL_LOCK: Mutex<()> = Mutex::new(());

struct InstallerTests;

impl InstallerTests {
    fn write_executable(path: &Path, marker: &str) {
        fs::write(path, format!("#!/bin/sh\nprintf '%s\\n' {marker}\n")).expect("write agent");
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).expect("chmod agent");
    }
}

#[test]
fn installer_writes_safe_idempotent_shims_and_preserves_shell_content() {
    let _guard = INSTALL_LOCK.lock().expect("installation lock");
    let directory = tempfile::tempdir().expect("temporary directory");
    let home = directory.path().join("home");
    let data_home = directory.path().join("data");
    let config_home = directory.path().join("config");
    let agent_bin = directory.path().join("agents");
    fs::create_dir_all(&agent_bin).expect("create agent bin");
    fs::create_dir_all(&home).expect("create home");
    fs::write(home.join(".bashrc"), "export EXISTING=1\n").expect("write shell startup");
    InstallerTests::write_executable(&agent_bin.join("pi"), "pi");
    InstallerTests::write_executable(&agent_bin.join("omp"), "omp");
    unsafe {
        std::env::set_var("PATH", &agent_bin);
        std::env::set_var("SHELL", "/bin/bash");
    }

    let fwalk = directory.path().join("fwalk");
    fs::write(&fwalk, "binary").expect("write fwalk path");
    let first =
        GlobalInstaller::install(&home, &data_home, &config_home, &fwalk).expect("install shims");
    let shim_dir = data_home.join("gbrennon/fwalk/bin");
    let pi_shim = fs::read_to_string(shim_dir.join("pi")).expect("read pi shim");
    let omp_shim = fs::read_to_string(shim_dir.join("omp")).expect("read omp shim");
    assert!(first.installed().iter().any(|name| name == "pi"));
    assert!(pi_shim.contains("fwalk-managed-agent-shim"));
    assert!(pi_shim.contains("proxy --agent pi"));
    assert!(
        pi_shim.contains(
            &agent_bin
                .join("pi")
                .canonicalize()
                .unwrap()
                .display()
                .to_string()
        )
    );
    assert!(omp_shim.contains("proxy --agent omp"));
    assert!(
        fs::metadata(shim_dir.join("pi"))
            .expect("pi metadata")
            .permissions()
            .mode()
            & 0o777
            == 0o700
    );
    let startup = fs::read_to_string(home.join(".bashrc")).expect("read startup");
    assert!(startup.contains("export EXISTING=1"));
    assert_eq!(startup.matches("fwalk managed PATH").count(), 2);

    let first_pi = pi_shim;
    let second = GlobalInstaller::install(&home, &data_home, &config_home, &fwalk)
        .expect("repeat installation");
    assert_eq!(first.shim_dir(), second.shim_dir());
    assert_eq!(first_pi, fs::read_to_string(shim_dir.join("pi")).unwrap());
    assert_eq!(startup, fs::read_to_string(home.join(".bashrc")).unwrap());
    let manifest =
        fs::read_to_string(config_home.join("gbrennon/fwalk/agents.json")).expect("read manifest");
    assert!(manifest.contains("pi"));
    assert!(manifest.contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn installer_skips_missing_agents_and_unowned_shims() {
    let _guard = INSTALL_LOCK.lock().expect("installation lock");
    let directory = tempfile::tempdir().expect("temporary directory");
    let home = directory.path().join("home");
    let data_home = directory.path().join("data");
    let config_home = directory.path().join("config");
    let empty_bin = directory.path().join("empty-bin");
    fs::create_dir_all(&empty_bin).expect("create empty bin");
    InstallerTests::write_executable(&empty_bin.join("pi"), "pi");
    fs::create_dir_all(data_home.join("gbrennon/fwalk/bin")).expect("create shim directory");
    fs::write(
        data_home.join("gbrennon/fwalk/bin/pi"),
        "#!/bin/sh\nuser-owned\n",
    )
    .expect("write unowned shim");
    unsafe {
        std::env::set_var("PATH", &empty_bin);
        std::env::set_var("SHELL", "/bin/zsh");
    }

    let report = GlobalInstaller::install(
        &home,
        &data_home,
        &config_home,
        &directory.path().join("fwalk"),
    )
    .expect("install with missing agents");
    assert!(report.installed().is_empty());
    assert!(report.skipped().contains(&"pi".to_string()));
    assert!(report.skipped().contains(&"omp".to_string()));
    assert!(!home.join(".zshrc").exists());
    assert_eq!(
        fs::read_to_string(data_home.join("gbrennon/fwalk/bin/pi")).unwrap(),
        "#!/bin/sh\nuser-owned\n"
    );
}
