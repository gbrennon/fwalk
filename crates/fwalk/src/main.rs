fn main() {
    if let Err(error) = fwalk::run_cli() {
        eprintln!("fwalk: {error}");
        std::process::exit(1);
    }
}
