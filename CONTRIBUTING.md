# Contributing

Thanks for helping to improve Adobe Firewall Block.

## Before you start

- For a bug or an idea, open an issue first.
- For a security problem, follow [SECURITY.md](SECURITY.md) instead.
- This tool doesn't bypass licensing. Changes that block Adobe's licensing or
  sign-in services, or hide licence warnings, won't be accepted.

## Make a change

1. Fork the repository and create a branch from `develop`.
2. Make your change, and add a test where it makes sense.
3. Run the same checks as the GitHub workflow:

   ```powershell
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

4. Add a line to [CHANGELOG.md](CHANGELOG.md) if users will notice the change.
5. Open a pull request to `develop`.

## Rules for the code

- Tests must never change the firewall.
- Only touch firewall rules whose names start with `AdobeFirewallBlock - `.
- Run Windows tools by their full path, because the program runs as
  administrator.

To support another app, see [docs/ADDING_APPS.md](docs/ADDING_APPS.md).

Everyone taking part is expected to follow the
[code of conduct](CODE_OF_CONDUCT.md).
