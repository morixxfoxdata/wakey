//! Closed-lid mode via `pmset -a disablesleep`. Needs root.
//!
//! Tries passwordless `sudo -n` first (works if a sudoers rule allows
//! /usr/bin/pmset), otherwise asks for the admin password via osascript.

use std::process::{Command, Stdio};

const PMSET: &str = "/usr/bin/pmset";

pub fn is_enabled() -> bool {
    Command::new(PMSET)
        .arg("-g")
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .any(|l| l.trim_start().starts_with("SleepDisabled") && l.trim_end().ends_with('1'))
        })
        .unwrap_or(false)
}

pub fn set(on: bool) -> bool {
    let v = if on { "1" } else { "0" };
    let sudo_ok = Command::new("/usr/bin/sudo")
        .args(["-n", PMSET, "-a", "disablesleep", v])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if !sudo_ok {
        let script = format!(
            "do shell script \"{PMSET} -a disablesleep {v}\" with administrator privileges \
             with prompt \"Wakey: 蓋を閉じたときのスリープ設定を変更します\""
        );
        let _ = Command::new("/usr/bin/osascript").args(["-e", &script]).status();
    }
    is_enabled() == on
}

const SUDOERS: &str = "/etc/sudoers.d/wakey";

/// True if sudo lets this user run exactly `pmset -a disablesleep 1`
/// without a password (the rule installed by `install_sudo_rule`).
pub fn has_sudo_rule() -> bool {
    Command::new("/usr/bin/sudo")
        .args(["-n", "-l", PMSET, "-a", "disablesleep", "1"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Installs a sudoers rule limited to the two disablesleep commands.
/// Asks once for the admin password. The rule is syntax-checked first.
pub fn install_sudo_rule() -> bool {
    let Ok(user) = std::env::var("USER") else { return false };
    if user.is_empty() || !user.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c)) {
        return false;
    }
    let rule = format!(
        "{user} ALL=(root) NOPASSWD: {PMSET} -a disablesleep 0, {PMSET} -a disablesleep 1\n"
    );
    let tmp = std::env::temp_dir().join(format!("wakey-sudoers-{}", std::process::id()));
    if std::fs::write(&tmp, rule).is_err() {
        return false;
    }
    let tmp_s = tmp.display().to_string();
    if tmp_s.contains(['\'', '"', '\\']) {
        return false;
    }
    let script = format!(
        "do shell script \"/usr/sbin/visudo -cf '{tmp_s}' && \
         /usr/bin/install -m 0440 -o root -g wheel '{tmp_s}' {SUDOERS}\" \
         with administrator privileges \
         with prompt \"Wakey: Touch IDで切り替えられるよう、初回だけ設定します\""
    );
    let _ = Command::new("/usr/bin/osascript").args(["-e", &script]).status();
    let _ = std::fs::remove_file(&tmp);
    has_sudo_rule()
}

/// Battery percentage and whether running on battery, from `pmset -g batt`.
pub fn battery() -> Option<(u8, bool)> {
    let out = Command::new(PMSET).args(["-g", "batt"]).output().ok()?;
    let s = String::from_utf8_lossy(&out.stdout);
    let on_battery = s.contains("'Battery Power'");
    let pct = s.split('%').next()?.rsplit(|c: char| !c.is_ascii_digit()).next()?;
    Some((pct.parse().ok()?, on_battery))
}

#[cfg(test)]
mod tests {
    #[test]
    fn battery_parses() {
        let (pct, _) = super::battery().expect("battery info");
        assert!(pct <= 100);
    }

    #[test]
    fn reads_current_state() {
        let raw = std::process::Command::new("/usr/bin/pmset").arg("-g").output().unwrap();
        let expected = String::from_utf8_lossy(&raw.stdout).contains("SleepDisabled\t\t1");
        assert_eq!(super::is_enabled(), expected);
    }
}
