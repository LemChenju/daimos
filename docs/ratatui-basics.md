# Ratatui Basics (Quick Start)

## 1. Core pieces
- Terminal setup (enter raw mode, alternate screen)
- App state (what to show)
- Render loop (draw UI each frame)
- Input handling (keys update state)

## 2. Minimal layout idea
```rust
// Pseudocode layout idea
// - left: list of notes
// - right: note viewer
// - bottom: help bar
```

## 3. Useful widgets
- `List` for menus
- `Paragraph` for text
- `Block` for borders and titles

## 4. Typical key handling
- Up/Down: move selection
- Enter: open selected note
- q: quit

## 5. App state sketch
```rust
enum View {
    Menu,
    Note,
}

struct App {
    view: View,
    notes: Vec<String>,
    selected: usize,
    scroll: u16,
}
```

## 6. Simple render loop flow
- Read input event
- Update `App`
- Call `terminal.draw(|f| draw_ui(f, &app))`

## 7. Tips
- Keep UI rendering pure: no file IO inside draw.
- Load notes on startup, keep text in memory.
- Use a status line to show current user.
