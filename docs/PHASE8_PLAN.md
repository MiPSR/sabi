# Phase 8: User-Space Applications Development Plan

## 1. Intermediate Goals (Sprint Roadmap)

*   **Sprint 1: Terminal UI (TUI) Framework**
    *   Define a minimal rendering surface for text mode and framebuffer modes.
    *   Implement layout primitives: rows, columns, and panes.
    *   Add screen invalidation and cursor state management.

*   **Sprint 2: Vi Editor Port**
    *   Port a minimal modal editor core.
    *   Wire file load/save through syscall-backed VFS.
    *   Map editor commands to kernel input events.

*   **Sprint 3: Text Buffer Management**
    *   Implement gap-buffer or rope-backed text storage.
    *   Track line boundaries and viewport offsets.
    *   Support undo/redo checkpoints.

*   **Sprint 4: Input Handling**
    *   Translate keyboard scan codes into editor actions.
    *   Add mouse/selection hooks for future TUI widgets.
    *   Normalize key repeat and modifier state.

## 2. Technical Requirements

### TUI Runtime
- No external crates in the core editor path.
- Rendering must remain backend-agnostic over a small trait surface.

### Editor Core
- Modal input handling for normal/insert/command modes.
- Explicit separation between text storage and screen rendering.

## 3. Integration Plan

1.  **TUI Core**: Provides the rendering and layout foundation.
2.  **Buffer**: Stores editor contents independently of the screen.
3.  **Input**: Maps kernel events to editor commands.
4.  **Vi**: Orchestrates TUI, buffer, and input into a usable editor.
