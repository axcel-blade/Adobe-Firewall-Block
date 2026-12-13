# Adobe Firewall Block

A small Windows command-line tool that stops chosen Adobe apps from connecting
to the internet. It adds outbound block rules to Windows Firewall, and can
remove them again at any time.

It is meant for licensed Adobe users who want more privacy or less background
traffic. It does not bypass licensing, and it leaves Adobe's licensing services
alone.

## Requirements

- Windows with Windows Firewall turned on
- [Rust](https://rustup.rs) 1.85 or newer, only if you build the tool yourself
- Administrator rights

## Download

Get `adobe-firewall-block.exe` from the
[latest release](https://github.com/axcel-blade/Adobe-Firewall-Block/releases/latest)
and double-click it. It isn't digitally signed, so Windows may show an "Unknown
publisher" warning.

## Build and run

In the project folder:

```powershell
cargo run --release
```

Windows asks for permission each time, because changing firewall rules needs
administrator rights. Choose **Yes** and the menu opens in a new window. If you
choose **No**, you can still scan and show the status, but not change rules.

After the first build, you can also double-click
`target\release\adobe-firewall-block.exe`.

## Menu

| Option | What it does |
|---|---|
| Scan for installed Adobe apps | Lists the apps found and their program files |
| Block apps | Blocks the apps you tick |
| Unblock apps | Removes the block from the apps you tick |
| Show status | Shows which apps are blocked |
| Remove all rules made by this tool | Removes every block, including those for uninstalled apps |
| Exit | Closes the tool; blocks stay in place |

**Keys:** Up/Down to move, Space to tick an app, Enter to choose, Esc to go
back, Ctrl+C to quit.

## What gets blocked

Only outgoing connections from each app's main program, such as
`Photoshop.exe`. Helper programs, Creative Cloud and Adobe's licensing services
can still connect, so some Adobe traffic will continue.

While an app is blocked:

- Online features may stop working, such as cloud files, fonts and AI tools.
- A subscription app may ask you to go online to verify your licence. Unblock
  it if that happens.

Each version is blocked separately. After upgrading to a new yearly version,
block the new one too.

## Supported apps

- **Creative Cloud:** Acrobat, Acrobat Reader, After Effects, Animate, Audition,
  Bridge, Character Animator, Dimension, Dreamweaver, Illustrator, InCopy,
  InDesign, Lightroom, Lightroom Classic, Media Encoder, Photoshop, Premiere
  (Pro) and Premiere Rush
- **Substance 3D:** Designer, Modeler, Painter, Sampler and Stager
- **Elements:** Photoshop Elements, Elements Organizer and Premiere Elements
- **Publishing and e-learning:** Captivate, Digital Editions, DNG Converter,
  FrameMaker and RoboHelp
- **Discontinued:** Encore, Fireworks, Flash Professional, Flash Builder, Muse,
  Prelude and SpeedGrade

Detection has only been tested with Acrobat, Illustrator and Photoshop. If an
installed app isn't found, its program file may have a different name.

Not supported:

- Adobe XD, Fresco and other apps installed in the `WindowsApps` folder
- The Creative Cloud desktop app, because it handles sign-in and licensing

Apps must be in the standard `Program Files\Adobe` or
`Program Files (x86)\Adobe` folder. To support another app, add its main
program to `src/products.rs`.

## Uninstall

Choose **Remove all rules made by this tool** before deleting the tool.
Otherwise the blocks stay in place.

If you have already deleted it, open **Windows Defender Firewall with Advanced
Security**, select **Outbound Rules**, and delete the rules whose names start
with `AdobeFirewallBlock - `.

## Development

```powershell
cargo test
```

The tests only read the firewall; they never change it.

| File | Purpose |
|---|---|
| `src/admin.rs` | Asks for administrator rights |
| `src/menu.rs` | Menu and messages |
| `src/scanner.rs` | Finds installed apps |
| `src/products.rs` | List of supported programs |
| `src/firewall.rs` | Adds, removes and lists rules |

## Help and contributing

- [Troubleshooting](docs/TROUBLESHOOTING.md)
- [Adding an app](docs/ADDING_APPS.md)
- [Support](SUPPORT.md)
- [Contributing](CONTRIBUTING.md)
- [Code of conduct](CODE_OF_CONDUCT.md)
- [Security policy](SECURITY.md)
- [Changelog](CHANGELOG.md)

## License

See [LICENSE](LICENSE).

This project is not affiliated with Adobe.
