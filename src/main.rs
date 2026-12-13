mod admin;
mod firewall;
mod menu;
mod products;
mod scanner;

fn main() {
    match admin::restart_as_admin() {
        Ok(true) => {
            println!("Opened in a new administrator window.");
            return;
        }
        Ok(false) => {}
        Err(error) => eprintln!("Could not ask for administrator rights: {error}"),
    }

    if let Err(error) = menu::run() {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}
