# Agent Router — openmidea

Read `docs/SESSION_MEMORY.md` and `docs/agent-architecture.json` before modifying modules.

## Constraints

- Keep every `.rs`, `.py`, and `.md` file at <= 200 lines (`docs/SESSION_MEMORY.md` <= 50 lines).
- Follow matte tactile design tokens in `src/theme.rs` (no neon, no blue/navy backgrounds, no glows).
- Never print or commit credentials from `~/.config/midea/device.json`.
- Run `python3 scripts/validate-architecture.py` and `cargo build --release` after changes.
