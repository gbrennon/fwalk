use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

struct CliInstallationTests;

impl CliInstallationTests {
    fn run() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let home = directory.path().join("home");
        let data_home = directory.path().join("data");
        let config_home = directory.path().join("config");
        let agent_bin = directory.path().join("agents");
        fs::create_dir_all(&home).expect("create home");
        fs::create_dir_all(&agent_bin).expect("create agent bin");
        for agent in ["pi", "omp"] {
            let path = agent_bin.join(agent);
            fs::write(&path, "#!/bin/sh\nexit 0\n").expect("write fake agent");
            fs::set_permissions(&path, fs::Permissions::from_mode(0o700))
                .expect("chmod fake agent");
        }

        let output = Command::new(env!("CARGO_BIN_EXE_fwalk"))
            .args(["init", "-g"])
            .env("HOME", &home)
            .env("XDG_DATA_HOME", &data_home)
            .env("XDG_CONFIG_HOME", &config_home)
            .env("PATH", &agent_bin)
            .env("SHELL", "/bin/bash")
            .output()
            .expect("run fwalk init -g");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let shim_dir = data_home.join("gbrennon/fwalk/bin");
        assert!(shim_dir.join("pi").is_file());
        assert!(shim_dir.join("omp").is_file());
        assert!(home.join(".bashrc").is_file());
        let shim_output = Command::new(shim_dir.join("pi"))
            .args(["--demo"])
            .current_dir(&home)
            .env("HOME", &home)
            .env("XDG_DATA_HOME", &data_home)
            .output()
            .expect("run installed pi shim");
        assert!(shim_output.status.success());
        let omp_output = Command::new(shim_dir.join("omp"))
            .args(["--demo"])
            .current_dir(&home)
            .env("HOME", &home)
            .env("XDG_DATA_HOME", &data_home)
            .output()
            .expect("run installed omp shim");
        assert!(omp_output.status.success());
    }
}

#[test]
fn init_global_installs_shims_through_cli() {
    CliInstallationTests::run();
}
