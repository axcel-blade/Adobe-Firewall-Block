# Security Policy

## Supported versions

Only the latest version gets security fixes.

## Report a vulnerability

Please don't open a public issue. On the repository's **Security** tab, choose
**Report a vulnerability** to send a private report.

Include:

- what the problem is and what an attacker could do with it
- the steps to reproduce it
- your Windows version and the version of this tool

## What matters most

The tool runs as administrator, so these are especially important:

- running a program or command that the user didn't choose
- changing or removing firewall rules that the tool didn't create
- gaining administrator rights without the Windows permission prompt

An Adobe app still reaching the internet through its helper programs is a known
limit, not a vulnerability. See
[What gets blocked](README.md#what-gets-blocked).
