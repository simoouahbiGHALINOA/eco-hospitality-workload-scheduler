# Architecture

## Components

- `StaffMember` captures staff skills and shift availability.
- `ServiceTask` models a room-linked task such as room turnover, guest request, housekeeping, or banquet setup, with priority, release time, finish deadline, duration, prerequisites, and optional shared equipment.
- `schedule_service` validates inputs and returns time-ordered `Assignment` and `DeferredTask` records.

The crate has no runtime dependencies. The executable in `src/main.rs` demonstrates turnover followed by inspection; downstream hotel systems can use the library directly.

## Planning flow

1. Validate identifiers, positive durations, deadline/shift windows, duplicate edges, and dependency references.
2. Detect cyclic task dependencies using Kahn's topological algorithm.
3. Consider ready work in deterministic priority, deadline, release-time, and identifier order. A dependent task is eligible only after its prerequisites finish.
4. Filter staff by skill coverage and search for the earliest slot that fits the shift and finish deadline without overlapping the same staff member, room, or optional shared resource.
5. Return assignments sorted by start time and a reason for each task deferred due to an unfulfilled prerequisite, missing skills, or scheduling constraints.

Intervals are half-open, permitting back-to-back work; deadlines apply to completion. The predictable greedy strategy does not guarantee a globally optimal schedule.

## Validation

Unit tests cover room-turnover dependencies, staff/room/equipment conflicts, qualification, missed deadlines, missing dependencies, and cycles. CI checks formatting, Clippy, tests, and compilation.
