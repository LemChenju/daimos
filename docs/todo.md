# Project Todo

## 1. First local prototype
- Build a simple Ratatui app that shows a static menu and a content pane.
- Add keyboard navigation: up/down, enter, q to quit.
- Load markdown files from a folder on disk.

## 2. Basic app structure
- Split code into modules (app state, ui, input handling).
- Add a scrollable viewer for a single markdown note.
- Add a list view for available notes.

## 3. SSH entry point
- Decide how users connect (OpenSSH + forced command, or a small SSH server).
- Prototype a login flow with a fixed user list.
- Log connection events for debugging.

## 4. User accounts and security
- Store users in a file or database.
- Use a password hashing library (Argon2 or bcrypt).
- Add login error handling and rate limiting.

## 5. Polish
- Add help footer with key bindings.
- Add a status line for current user and note name.
- Add graceful shutdown and cleanup.
