# HTML Snake

Path: `prototypes/html/index.html`. Single self-contained file — no build step, no dependencies.

20x20 grid, 120ms tick, arrow/WASD steering, space pause, enter restart, score + best (persisted in `localStorage`).

Run: open `index.html` in a browser (or `python3 -m http.server` from the repo root).

## Challenges

- Key-event dispatch during browser verification: dispatching `keydown` on `window` did nothing because the listener is attached to `document`; and the snake had already hit a wall in the gap between browser calls, freezing the board at "game over". Resolution: dispatch on `document` and send `enter` to restart before asserting movement.
