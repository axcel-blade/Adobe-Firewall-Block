use std::{
    env, io,
    path::PathBuf,
    process::{Command, Output},
};

use crate::scanner::App;

/// Every rule name starts with this, so we only ever touch our own rules.
const RULE_PREFIX: &str = "AdobeFirewallBlock - ";

/// Where Windows stores its firewall rules. Unlike netsh output, this text is
/// the same in every Windows language.
const RULES_KEY: &str =
    r"HKLM\SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\FirewallRules";

/// A rule made by this tool.
#[derive(Debug, PartialEq, Eq)]
pub struct Rule {
    pub app_name: String,
    /// False if the rule was turned off or changed outside this tool.
    pub blocking: bool,
}

/// Blocks outbound traffic from the app's main program.
/// Any earlier rule for it is replaced, so there are no duplicates.
pub fn block(app: &App) -> io::Result<()> {
    remove(&app.name)?;
    let output = netsh(&add_args(app))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(netsh_error(&output))
    }
}

/// Lists this tool's rules, including those for apps since uninstalled.
/// Doesn't need admin rights.
pub fn rules() -> io::Result<Vec<Rule>> {
    let output = system_command("reg.exe")
        .args(["query", RULES_KEY])
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other("could not read the firewall rules"));
    }
    let mut rules: Vec<_> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(parse_rule)
        .collect();
    rules.sort_by(|a, b| a.app_name.cmp(&b.app_name));
    Ok(rules)
}

/// Reads a line such as `{id} REG_SZ v2.33|Action=Block|Active=TRUE|Name=...|`.
/// Returns `None` for rules that aren't ours.
fn parse_rule(line: &str) -> Option<Rule> {
    let fields: Vec<_> = line.trim().split('|').collect();
    let app_name = fields
        .iter()
        .find_map(|field| field.strip_prefix("Name="))?
        .strip_prefix(RULE_PREFIX)?;
    Some(Rule {
        app_name: app_name.to_string(),
        blocking: ["Action=Block", "Active=TRUE", "Dir=Out"]
            .iter()
            .all(|wanted| fields.contains(wanted)),
    })
}

/// Removes the rule for the named app. Returns `false` if it had none.
pub fn remove(app_name: &str) -> io::Result<bool> {
    if !has_rule(app_name)? {
        return Ok(false);
    }
    let output = netsh(&rule_args("delete", app_name))?;
    if output.status.success() {
        Ok(true)
    } else {
        Err(netsh_error(&output))
    }
}

/// netsh fails when no rule has the given name. Its text is translated on
/// non-English Windows, so only the exit code is used.
fn has_rule(app_name: &str) -> io::Result<bool> {
    Ok(netsh(&rule_args("show", app_name))?.status.success())
}

fn rule_args(verb: &str, app_name: &str) -> Vec<String> {
    let mut args: Vec<String> = ["advfirewall", "firewall", verb, "rule"]
        .map(String::from)
        .to_vec();
    args.push(format!("name={RULE_PREFIX}{app_name}"));
    args
}

fn add_args(app: &App) -> Vec<String> {
    let mut args = rule_args("add", &app.name);
    args.extend(["dir=out", "action=block", "profile=any", "enable=yes"].map(String::from));
    args.push(format!("program={}", app.program.display()));
    args
}

fn netsh(args: &[String]) -> io::Result<Output> {
    system_command("netsh.exe").args(args).output()
}

/// Uses the full path, so an elevated run can't pick up another program with
/// the same name.
fn system_command(program: &str) -> Command {
    let windows = env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    Command::new(PathBuf::from(windows).join("System32").join(program))
}

fn netsh_error(output: &Output) -> io::Error {
    let message = String::from_utf8_lossy(&output.stdout).trim().to_string();
    io::Error::other(if message.is_empty() {
        format!("netsh failed ({})", output.status)
    } else {
        message
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        App {
            name: "Scanner Test 0000".into(),
            program: r"C:\Program Files\Adobe\Test\Photoshop.exe".into(),
        }
    }

    #[test]
    fn block_rule_is_outbound_and_for_one_program() {
        assert_eq!(
            add_args(&app()).join("|"),
            "advfirewall|firewall|add|rule|name=AdobeFirewallBlock - Scanner Test 0000\
             |dir=out|action=block|profile=any|enable=yes\
             |program=C:\\Program Files\\Adobe\\Test\\Photoshop.exe"
        );
    }

    /// Only reads the firewall.
    #[test]
    fn unknown_app_has_no_rule() {
        assert!(!has_rule(&app().name).unwrap());
    }

    /// Only reads the firewall.
    #[test]
    fn rules_can_be_read() {
        rules().unwrap();
    }

    #[test]
    fn parses_only_our_rules() {
        let line = |active: &str, name: &str| {
            format!(
                "    {{1}}    REG_SZ    v2.33|Action=Block|Active={active}|Dir=Out\
                 |App=C:\\Adobe\\Photoshop.exe|Name={name}|"
            )
        };
        let rule = |blocking| {
            Some(Rule {
                app_name: "Photoshop 2027".into(),
                blocking,
            })
        };
        let ours = "AdobeFirewallBlock - Photoshop 2027";

        assert_eq!(parse_rule(&line("TRUE", ours)), rule(true));
        assert_eq!(parse_rule(&line("FALSE", ours)), rule(false));
        assert_eq!(parse_rule(&line("TRUE", "Smart Connect")), None);
        assert_eq!(parse_rule(""), None);
    }
}
