# Security policy

## Supported versions

Only the latest release receives security fixes.

## Reporting a vulnerability

Please **do not open a public issue** for a security problem.
Use GitHub's private reporting instead: *Security* tab → *Report a vulnerability*.

Include what you found, how to reproduce it and which version and system you use.
We aim to answer within a week and will credit you in the changelog unless you prefer otherwise.

## Scope

Magic To-Do is a local-first desktop app: it has no account, no server and makes no network requests.
The most relevant areas are the local database, the backup import, the window permissions
(`src-tauri/capabilities/`) and the Content Security Policy (`src-tauri/tauri.conf.json`).
