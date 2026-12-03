# Party balance replay — ledger.rs

Status: D2 candidate; unclaimed local design; proposed interfaces, not implemented.
Source: rust/crates/common/src/ledger.rs
Commit: 0801fdb6807c99f985a6a8ace878cf9de42345c6
Blob: 59a910da33250918945d6c4d50e9ce5c8f9facb4
Inspection: complete source.

## Source assessment
`replayed_balances` takes JSON entries, a party field and movement callback returning i8. Missing party/type become empty strings; malformed amount becomes zero; unknown movement may be zero; direction magnitude is ignored. First-seen order is maintained with linear search. Tests cover invoices, payments, memo and negative opening movement. This helper is not the authoritative double-entry ledger.
## Proposed contract
Own pure party-balance projection only. Define ValidatedMovement {event_id, scoped_party, unit_revision, sequence, amount, direction, rule_revision}; Direction = Increase | Decrease | ExplicitNonPosting. Domain owns transaction-type mapping; unknown type is an error, not a memo. Replay consumes a consistent authorized Book snapshot or ordered stream, returns Result<Projection, ReplayError>. Validate identity, unit, exact amount, event uniqueness, monotonic sequence and rule revision before applying. No cross-unit summation. Use indexed map keyed by scoped party and unit, plus first-movement order vector; expected linear aggregation with hash index or O(n log p) ordered index. Explicit zero movement does not create a party unless domain policy says so. Signed amount semantics must be defined by domain; do not double-negate reversals. Apply checked Money operations; on any invalid entry return error and last verified checkpoint, never a complete-looking partial balance. Projection receipt binds source snapshot, sequence range, rule revisions and digest. Checkpoints are derived, not authoritative, and invalidate on history correction. Stream under configurable memory/work budgets with deterministic spill or explicit resumable failure. No arbitrary business ceiling.
## Integration and migration
Inspect debtor/creditor consumers, posting sequence and Book authorization before signature freeze. Reconcile old projection with strict replay, report differences and quarantine corrupt records; never auto-adjust ledger to match old report. Read only committed events; concurrent writes after snapshot are excluded. Audit corrections via linked entries. Keep data local and scope-bound; diagnostics expose event reference only to authorized operators. Safe Rust, no I/O or global state in pure replay. Cancellation preserves last committed checkpoint; reporting failure cannot change ledger.
## Acceptance criteria
1. Invoice/payment example produces 600 exactly.
2. Malformed amount fails instead of zeroing.
3. Missing party cannot create empty identity.
4. Unknown movement fails; explicit memo is ignored.
5. Duplicate event cannot double-count.
6. Out-of-order sequence is rejected.
7. Different currencies remain separate.
8. Large ledger scales without quadratic party lookup.
9. Checkpoint resume equals uninterrupted replay.
10. Concurrent posting cannot alter pinned projection.

## Freeze gate
Resolve nested instructions, actual consumers, shared contracts and acceptance evidence before D4; explicit digest approval before D5. No runtime verification claimed.
