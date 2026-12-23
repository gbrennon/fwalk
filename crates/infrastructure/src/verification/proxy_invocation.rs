use std::path::PathBuf;

pub struct ProxyInvocation {
    pub cwd: PathBuf,
    pub fake_agent: PathBuf,
    pub profile: Option<String>,
    pub home: PathBuf,
    pub data_home: PathBuf,
    pub config_home: PathBuf,
    pub output_dir: PathBuf,
}
