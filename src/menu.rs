use std::{fmt, io};

use inquire::{Confirm, InquireError, MultiSelect, Select};

use crate::{
    admin, firewall,
    scanner::{self, App},
};

#[derive(Clone, Copy)]
enum Action {
    Scan,
    Block,
    Unblock,
    Status,
    RemoveAll,
    Exit,
}

impl Action {
    const ALL: [Action; 6] = [
        Action::Scan,
        Action::Block,
        Action::Unblock,
        Action::Status,
        Action::RemoveAll,
        Action::Exit,
    ];
}

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Action::Scan => "Scan for installed Adobe apps",
            Action::Block => "Block apps",
            Action::Unblock => "Unblock apps",
            Action::Status => "Show status",
            Action::RemoveAll => "Remove all rules made by this tool",
            Action::Exit => "Exit",
        })
    }
}

/// Shows the main menu until the user exits. Esc goes back, Ctrl+C quits.
pub fn run() -> Result<(), InquireError> {
    println!("Adobe Firewall Block");
    println!("--------------------");
    if !admin::is_admin() {
        println!(
            "Not running as administrator: you can scan and see the status, but not change rules."
        );
    }

    loop {
        let result = Select::new("What do you want to do?", Action::ALL.to_vec())
            .prompt()
            .and_then(handle);

        match result {
            Ok(true) => println!(),
            Ok(false) | Err(InquireError::OperationInterrupted) => break,
            Err(InquireError::OperationCanceled) => println!("Cancelled.\n"),
            Err(error) => return Err(error),
        }
    }

    println!("Goodbye!");
    Ok(())
}

/// Runs one action. Returns `false` when the program should exit.
fn handle(action: Action) -> Result<bool, InquireError> {
    match action {
        Action::Scan => show_apps(),
        Action::Block => change_apps("block", block_app)?,
        Action::Unblock => change_apps("unblock", unblock_app)?,
        Action::Status => show_status(),
        Action::RemoveAll => remove_all()?,
        Action::Exit => return Ok(false),
    }
    Ok(true)
}

fn show_apps() {
    let apps = scanner::scan();
    if apps.is_empty() {
        println!("No Adobe apps found.");
        return;
    }
    println!("Found {} Adobe app(s):", apps.len());
    for app in apps {
        println!("  {app}\n    {}", app.program.display());
    }
}

fn show_status() {
    let rules = match firewall::rules() {
        Ok(rules) => rules,
        Err(error) => return println!("Could not show the status: {error}"),
    };
    let apps = scanner::scan();
    if apps.is_empty() && rules.is_empty() {
        return println!("No Adobe apps or rules found.");
    }

    for app in &apps {
        let rule = rules.iter().find(|rule| rule.app_name == app.name);
        let status = match rule {
            Some(rule) if rule.blocking => "blocked",
            Some(_) => "not blocked (its rule was turned off or changed)",
            None => "not blocked",
        };
        println!("  {app}: {status}");
    }
    for rule in &rules {
        if !apps.iter().any(|app| app.name == rule.app_name) {
            println!("  {}: rule exists, but app not found", rule.app_name);
        }
    }
}

fn remove_all() -> Result<(), InquireError> {
    if !can_change_rules() {
        return Ok(());
    }
    let rules = match firewall::rules() {
        Ok(rules) => rules,
        Err(error) => {
            println!("Could not read the rules: {error}");
            return Ok(());
        }
    };
    let mut names: Vec<_> = rules.into_iter().map(|rule| rule.app_name).collect();
    // Removing by name also removes duplicates of that rule.
    names.dedup();
    if names.is_empty() {
        println!("There are no rules to remove.");
        return Ok(());
    }

    if confirm(&format!("Remove the rules for {}?", names.join(", ")))? {
        for name in &names {
            match firewall::remove(name) {
                Ok(_) => println!("  {name}: rule removed"),
                Err(error) => println!("  {name}: could not remove the rule ({error})"),
            }
        }
    }
    Ok(())
}

/// Explains what to do when the program isn't running as administrator.
fn can_change_rules() -> bool {
    let admin = admin::is_admin();
    if !admin {
        println!(
            "To change rules, restart this tool and choose Yes when Windows asks for permission."
        );
    }
    admin
}

fn block_app(app: &App) -> io::Result<&'static str> {
    firewall::block(app)?;
    Ok("blocked")
}

fn unblock_app(app: &App) -> io::Result<&'static str> {
    Ok(if firewall::remove(&app.name)? {
        "unblocked"
    } else {
        "was not blocked"
    })
}

fn change_apps(
    verb: &str,
    change: fn(&App) -> io::Result<&'static str>,
) -> Result<(), InquireError> {
    if !can_change_rules() {
        return Ok(());
    }

    let installed = scanner::scan();
    if installed.is_empty() {
        println!("No Adobe apps found.");
        return Ok(());
    }

    let apps =
        MultiSelect::new(&format!("Which apps do you want to {verb}?"), installed).prompt()?;

    if apps.is_empty() {
        println!("No apps selected.");
        return Ok(());
    }

    let names: Vec<_> = apps.iter().map(|app| app.name.as_str()).collect();
    let names = names.join(", ");
    if confirm(&format!("Do you want to {verb} {names}?"))? {
        for app in &apps {
            match change(app) {
                Ok(outcome) => println!("  {app}: {outcome}"),
                Err(error) => println!("  {app}: could not {verb} ({error})"),
            }
        }
    }
    Ok(())
}

fn confirm(question: &str) -> Result<bool, InquireError> {
    let confirmed = Confirm::new(question).with_default(false).prompt()?;
    if !confirmed {
        println!("Nothing changed.");
    }
    Ok(confirmed)
}
