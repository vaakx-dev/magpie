# Agent Guidelines

- **Never sleep-poll**: Do not run `sleep ...; ls ...` or polling loops to wait for a background build or command. After starting a command with `run_background`, end your turn immediately so the system wakes you when the job finishes.
- **Keep parallel worktree builds lean**: Never run `--release` (thin LTO) inside parallel worktrees. Iterate with `cargo check` and targeted debug tests (which hit the global `sccache`), and run a single `--release` build after merging.
