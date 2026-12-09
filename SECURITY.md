# Security Policy

Wakey changes a system power setting and, if you opt in to Touch ID, installs
a sudoers rule. Security reports are welcome.

## Reporting a vulnerability

Please **do not open a public issue**. Use GitHub's private reporting instead:
**Security → Report a vulnerability** on this repository.

You can expect a first reply within a week.

## Supported versions

Only the latest release receives fixes.

## Verifying a download

Each release lists the SHA-256 of the DMG. Check it before opening:

```sh
shasum -a 256 Wakey-<version>.dmg
```

The DMG and the app are signed with a Developer ID and notarized by Apple:

```sh
spctl -a -vv -t open --context context:primary-signature Wakey-<version>.dmg
```

## What the sudoers rule allows

The optional Touch ID setup adds `/etc/sudoers.d/wakey`, which lets your user
run exactly two commands as root without a password:

```
/usr/bin/pmset -a disablesleep 0
/usr/bin/pmset -a disablesleep 1
```

Touch ID is checked by the app itself. Other programs running as your user can
run these two commands without it. Remove the rule with
`sudo rm /etc/sudoers.d/wakey`.
