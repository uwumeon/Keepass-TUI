# Keepass-TUI

A terminal-based interface for opening and editing existing KeePass databases.

> **Status:** early development. Do not use this project as the only copy of an important password database.

## Goals

- Open existing KeePass `.kdbx` databases.
- Navigate groups and entries in a keyboard-driven TUI.
- View and edit entry fields.
- Save changes back to a KeePass-compatible database format.
- Keep cryptographic operations inside a maintained KeePass library; this project will not implement its own encryption.

## Security

This repository is public and contains source code only.

**Never commit any of the following:**
- KeePass database files (`.kdbx`, `.kdb`) or their backups.
- Key files (`.key`, `.keyx`, `.keyfile`).
- Master passwords, recovery material, exports, or other secrets.

The repository's `.gitignore` excludes common database and key-file extensions. This is a safeguard, not a substitute for checking every staged file before committing.

Use a disposable test database while the application is under development. Keep a separate backup before testing any write operation.

## Planned stack

- Rust
- Ratatui for the terminal interface
- Crossterm for terminal input
- A KeePass-compatible Rust library for KDBX parsing and writing

The exact KDBX read/write compatibility will be documented after testing against KeePassXC-generated test databases.

## Development

The build instructions and dependencies will be added with the first working application skeleton.
