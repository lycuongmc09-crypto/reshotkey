# swarm_plan.md - ResHotkey Rust rewrite (shape: rewrite, size: L)
Repo map: src/lib.rs (config/hotkey/display) | src/main.rs MAIN-ONLY (CLI+single-instance) | src/app.rs UI | src/tray.rs + src/autostart.rs | tests/ | CI: .github/workflows/build.yml (windows-latest)
Contract: CONTRACT.md v2 (frozen, foundation commit) | Check: GH Actions: cargo test --release + cargo build --release + artifact
Foundation: skeleton compile + CI run #1 (deps resolve)
## Cards
- T1 | role: implementer | files: src/config.rs | deps: - | accept: CI green (cargo test/build) | critical: yes | status: todo | tries: 0
- T2 | role: implementer | files: src/hotkey.rs | deps: - | accept: CI green | critical: yes | status: todo | tries: 0
- T3 | role: implementer | files: src/display.rs | deps: - | accept: CI green + local --list targeted | critical: yes | status: todo | tries: 0
- T4 | role: implementer | files: src/tray.rs, src/autostart.rs | deps: T1 | accept: CI green | critical: yes | status: todo | tries: 0
- T5 | role: implementer | files: src/app.rs | deps: T1,T2,T3,T4 | accept: CI green | critical: yes | status: todo | tries: 0
- T6 | role: test-writer | files: tests/config_test.rs, tests/hotkey_test.rs, tests/mode_logic_test.rs | deps: T1,T2,T3 | accept: cargo test --release green on CI (expect green) | status: todo | tries: 0
- T7 | role: polisher | files: README.md | deps: T5 | accept: README accurate vs final UI | status: todo | tries: 0
- T8 | role: verifier | files: none (read-only) | deps: T1-T7 + CI green | accept: gh run watch exit 0 + artifact --version/--list local targeted | status: todo | tries: 0
## Critical path
T1/T2/T3 -> T4/T5 -> CI green -> T6/T7 -> T8
## Log
- foundation v0: skeleton + contract + workflow; repo created; CI run #1 pending
