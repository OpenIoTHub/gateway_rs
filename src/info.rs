pub static VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn build_version(version: &str, commit: &str, date: &str, built_by: &str) -> String {
    let v = if version.is_empty() { VERSION } else { version };
    format!(
        "{}\ncommit: {}\nbuilt at: {}\nbuilt by: {}",
        v, commit, date, built_by
    )
}

pub fn print_logo() {
    println!("                                                                             ");
    println!(" ,-----.                       ,--.      ,--------.,--.  ,--.        ,--.    ");
    println!("'  .-.  ' ,---.  ,---. ,--,--, |  | ,---.'--.  .--'|  '--'  |,--.,--.|  |-.  ");
    println!("|  | |  || .-. || .-. :|      \\|  || .-. |  |  |   |  .--.  ||  ||  || .-. ' ");
    println!("'  '-'  '| '-' '\\   --.|  ||  ||  |' '-' '  |  |   |  |  |  |'  ''  '| `-' | ");
    println!(" `-----' |  |-'  `----'`--''--'`--' `---'   `--'   `--'  `--' `----'  `---'   ");
    println!("         `--'               from https://github.com/OpenIoTHub/gateway-rs     ");
}
