# Keepass-TUI

A keyboard-driven terminal interface for opening and editing existing KeePass databases.

> **Status:** early development. The first milestone is deliberately read-only. Do not use this project as the only copy of an important password database.

## Current milestone

- Opens a `.kdbx` file supplied as a command-line argument.
- Prompts for the master password without echoing it to the terminal.
- Uses the Rust `keepass` crate for database parsing and decryption.
- Shows the root group, its direct child groups, and its direct entries.
- Supports keyboard navigation with arrow keys or `j` / `k`.
- Does not display passwords and does not write to the database.

## Build

Install Rust and Cargo, then run:

```sh
cargo check
cargo run -- /path/to/test-database.kdbx
```

Use a disposable test database while the application is under development.

## Planned work

1. Browse nested groups and entries.
2. Open an entry and reveal protected fields only on explicit request.
3. Add and edit entries and groups.
4. Implement safe saving with a backup and compatibility tests against KeePassXC.

## Security

This repository is public and contains source code only.

**Never commit any of the following:**
- KeePass database files (`.kdbx`, `.kdb`) or their backups.
- Key files (`.key`, `.keyx`, `.keyfile`).
- Master passwords, recovery material, exports, or other secrets.

The repository's `.gitignore` excludes common database and key-file extensions. This is a safeguard, not a substitute for checking every staged file before committing.

Keep a separate backup before testing any future write operation.
