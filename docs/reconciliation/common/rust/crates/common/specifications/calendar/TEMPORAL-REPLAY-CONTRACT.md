# Temporal Replay Contract

Status: proposed supplemental contract, Batch 48. No implementation qualification.

## Evidence
Pinned repository commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`; `rust/crates/common/calendar/CALENDAR-DESIGN.md` blob `94e7f702d5e14c2a68409efc01699015f4f31e11`. Opening section inspected only; full comparison pending.

## Ownership
Clock acquisition belongs to runtime; accounting owns fiscal policy; calendar owns date computation.

## Interface
Input: Instant or local date, calendar, zone edition, business-day convention.
Output: Resolved date or instant with edition and ambiguity resolution.
All reference editions must be explicit and immutable for replay. Use existing candidate modules and shared canonical identifiers; no new Rust file candidates are authorised by this supplement.

## Failure semantics
Reject ambiguous local time without explicit fold policy; missing holiday coverage is not a working day assumption. Resource exhaustion returns a typed failure without partial authoritative mutation. Offline execution uses pinned local evidence or returns unavailable. No network fallback inside pure computation.

## Acceptance and migration
Test DST gaps/folds, leap dates, holiday revisions and replay using pinned editions. Compare legacy consumers before replacing interfaces. Require cross-platform canonical replay, negative tests and independent review. Retain old interfaces until compatibility evidence and migration approval exist.

## Traceability
Supplement to the existing OVL/CO/DA/FC registers and the calendar reconciliation working document. Individual finding closure is not asserted; exact per-finding mapping remains a review gate.


## Batch 53 — Foundational integrity

FI-03 and FI-04 require explicit clock failure, exact instants, strict civil date validation and checked arithmetic; FI-07 requires replay without host clock.


## Batch 66 — Temporal and historical qualification

TC-01/06/09/10 require exact instants, explicit time scale and zone edition, half-open intervals, separate knowledge cutoff and typed missing evidence. Reject invalid civil dates; replay must not read host time.


## Batch 70 — concurrency reconciliation

CD-07 separates wall, monotonic and logical time; clock failure cannot substitute epoch. Capture event time for replay.

See `assurance/CONCURRENCY-DISTRIBUTED-QUALIFICATION.md` for acceptance and evidence.
