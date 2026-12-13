# Troubleshooting

## The tool says it isn't running as administrator

Restart it and choose **Yes** when Windows asks for permission. On a work or
school computer, you may need an administrator's help.

## My Adobe app isn't listed

- The app must be in `Program Files\Adobe` or `Program Files (x86)\Adobe`.
- Apps installed in the `WindowsApps` folder, such as Adobe XD and Fresco,
  aren't supported.
- Its program file may have a name the tool doesn't know. See
  [ADDING_APPS.md](ADDING_APPS.md).

## An app is blocked but still connects

Only the app's main program is blocked. Helper programs and Creative Cloud can
still connect. Also check that Windows Firewall is turned on.

## The status says the rule was turned off or changed

Someone edited the rule in Windows Firewall. Block the app again to replace it.

## The status says the app was not found

The app was uninstalled or upgraded, but its old rule is still there. Choose
**Remove all rules made by this tool**, then block the apps you want again.

## My app asks me to go online

Subscription apps check their licence from time to time. Unblock the app, let it
connect, then block it again.

## `cargo build` fails with "Access is denied"

The tool is still open. Close its window and try again.
