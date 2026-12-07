fn main() {
    if let Err(error) = fwalk::CliRunner::run() {
        eprintln!("fwalk: {error}");
        std::process::exit(1);
    }
}
