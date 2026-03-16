pub static VERSION: &str = env!("CARGO_PKG_VERSION");

pub static COMMIT: &str = match option_env!("GIT_COMMIT") {
    Some(v) => v,
    None => "",
};

pub static BUILD_DATE: &str = match option_env!("BUILD_DATE") {
    Some(v) => v,
    None => "",
};

pub fn full_version() -> String {
    format!(
        "{}\ncommit: {}\nbuilt at: {}\nbuilt by: rustc",
        VERSION, COMMIT, BUILD_DATE
    )
}

pub fn print_logo() {
    println!("                                                                             ");
    println!(" ,-----.                       ,--.      ,--------.,--.  ,--.        ,--.    ");
    println!("'  .-.  ' ,---.  ,---. ,--,--, |  | ,---.'--.  .--'|  '--'  |,--.,--.|  |-.  ");
    println!("|  | |  || .-. || .-. :|      \\|  || .-. |  |  |   |  .--.  ||  ||  || .-. ' ");
    println!("'  '-'  '| '-' '\\   --.|  ||  ||  |' '-' '  |  |   |  |  |  |'  ''  '| `-' | ");
    println!(" `-----' |  |-'  `----'`--''--'`--' `---'   `--'   `--'  `--' `----'  `---'   ");
    println!(
        "         `--'               from https://github.com/OpenIoTHub/gateway-rs  v{}",
        VERSION
    );
}
