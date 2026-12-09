# ECO Hospitality Workload Scheduler

A deterministic Rust scheduling library and CLI for hotel room turnover, housekeeping, guest requests, and banquet setup. It assigns service tasks to qualified staff while meeting guest-ready deadlines and coordinating room access, staff shifts, prerequisites, and shared carts or equipment.

## Scheduling model

Times are unsigned integer minutes on a caller-defined planning horizon. A task's deadline is its latest permitted **finish** time. Assignments use half-open intervals `[start, end)`, so back-to-back work is allowed.

The scheduler:

- Orders ready work by descending priority, then earliest deadline, availability, and identifier.
- Requires prerequisite tasks (for example, room turnover before inspection) to finish first; missing dependencies and cycles are rejected.
- Assigns staff only when their skills cover all task requirements.
- Respects shift times, task availability, deadlines, exclusive staff time, exclusive room access, and optional shared-resource reservations.
- Reports tasks deferred for a prerequisite, lack of qualified staff, or lack of a feasible deadline/slot.

This is a deterministic greedy planner, not an optimal global solver. The caller owns persistence, time-zone conversion, and the mapping of property-management events to room and resource identifiers.

## Run

```powershell
cargo run
```

The example schedules room 318 turnover before the post-turnover inspection.

## Validate

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --all-targets
```

## Documentation

- [Architecture and scheduling behavior](docs/architecture.md)
- [Project page](docs/index.html)

## GitHub Pages

The static project page is published from `main` under `/docs`. The deployment workflow is also available for repositories with GitHub Actions runners enabled.
