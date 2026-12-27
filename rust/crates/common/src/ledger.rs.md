# Exact subsidiary balance replay

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| A balance is the replay of the party's own entries | `a_partys_balance_is_the_replay_of_its_own_entries` |
| An amount that cannot be read gives no balance and names the entry, unless the entry moves nothing (B103-07-B) | `an_amount_that_cannot_be_read_gives_no_balance_and_names_the_entry` |
| No amount at all is zero, because both ledgers accepted such an entry until 2026-12-27. They refuse a new one | `an_amount_that_cannot_be_read_gives_no_balance_and_names_the_entry` |

Pinned source: [rust/crates/common/src/ledger.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/ledger.rs). Git blob `59a910da33250918945d6c4d50e9ce5c8f9facb4`.

**Observed at the pin.** replayed_balances walks caller-ordered rows, obtains direction via caller function, and returns parties in first movement order; nonmoving entries add no party.

**Implementation and preservation contract.** Preserve exact Money accumulation and order. No interpretation of transaction kind, persistence, completeness or posting authority in replay itself.

**Acceptance and floor.** Use debit then credit same party, no-movement party, exact long decimal inputs and alternating first-seen parties.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Replay completeness and original ordering

[Review scope](../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `59a910da33250918945d6c4d50e9ce5c8f9facb4`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Common provides arithmetic; party subledger owns movement taxonomy and qualified source cut.

**Typed input and preconditions:** BookScope, PartyId, sorted immutable EntryId plus Sequence, MovementVersion, exact Money and completeness evidence.

**Required result:** Apply each unique record once, explicit non-movement retained for audit; report scoped totals plus input digest and verified coverage watermark. Consume posting receipts independently if claiming ledger effects.

**Failure/no-effect boundary:** Pinned replay helper defaults malformed amounts to zero and may include blank parties for applicable directions; a protected replay must return Incomplete and withhold certified totals for malformed recognized movements.

**Acceptance cases (NotRun):**

- B103-07-A: Invoice 40 and applicable receipt 15 from same complete cut yield 25 under the supplied movement version.
- B103-07-B: Malformed applied receipt or missing party prevents certification; unrelated Book rows are not folded in; no extra posting.


## Replay accumulator with complete disjoint coverage

### Ownership

This file owns exact signed accumulation over caller-qualified typed inputs.

### Does not own

This file does not own deciding which commercial movements qualify or changing their ledger state.

### Invariants

Preserve legacy replayed_balances text and zero fallback. Typed replay requires admitted currency, movement and stable scoped keys; bad amounts are not zero. Resumed pages must have disjoint verified coverage or report overlap, and no mixing currencies or party namespaces. Common applies caller-provided signed semantics only.

### Integration

~~~text
Caller-qualified scoped movement stream
   ↓
Replay accumulator with complete disjoint coverage
   ↓
Consumer reconciliation summary
~~~

### Scalability

Use paged resumable accumulators instead of requiring the set to fit memory; keep exact currency partitions.

### Determinism

Freeze caller movement policy identifier and ordered source cut so retries cannot double-add.

### Resource safety

Use safe Rust and reject incompatible partitions before arithmetic.

### Errors

MissingAmount, CurrencyMismatch, OverlapOrCoverageUnknown.

### Serialization

Movement scope and ID, sign policy, exact amount/currency, accumulator cutoff and coverage set.

### Testing

**Proposed; NotRun.** USD 12, -5 and 3 gives USD 10. Repeat overlapping second page does not add -5 twice; an EUR row remains separate.

---

## Reconciled contract: Party balance replay — ledger.rs

> Merged unchanged from the former design overlay. It was written against commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Party balance replay — ledger.rs

Status: D2 candidate; unclaimed local design; proposed interfaces, not implemented.
Source: rust/crates/common/src/ledger.rs
Commit: 0801fdb6807c99f985a6a8ace878cf9de42345c6
Blob: 59a910da33250918945d6c4d50e9ce5c8f9facb4
Inspection: complete source.

### Source assessment
`replayed_balances` takes JSON entries, a party field and movement callback returning i8. Missing party/type become empty strings; malformed amount becomes zero; unknown movement may be zero; direction magnitude is ignored. First-seen order is maintained with linear search. Tests cover invoices, payments, memo and negative opening movement. This helper is not the authoritative double-entry ledger.
### Proposed contract
Own pure party-balance projection only. Define ValidatedMovement {event_id, scoped_party, unit_revision, sequence, amount, direction, rule_revision}; Direction = Increase | Decrease | ExplicitNonPosting. Domain owns transaction-type mapping; unknown type is an error, not a memo. Replay consumes a consistent authorized Book snapshot or ordered stream, returns Result<Projection, ReplayError>. Validate identity, unit, exact amount, event uniqueness, monotonic sequence and rule revision before applying. No cross-unit summation. Use indexed map keyed by scoped party and unit, plus first-movement order vector; expected linear aggregation with hash index or O(n log p) ordered index. Explicit zero movement does not create a party unless domain policy says so. Signed amount semantics must be defined by domain; do not double-negate reversals. Apply checked Money operations; on any invalid entry return error and last verified checkpoint, never a complete-looking partial balance. Projection receipt binds source snapshot, sequence range, rule revisions and digest. Checkpoints are derived, not authoritative, and invalidate on history correction. Stream under configurable memory/work budgets with deterministic spill or explicit resumable failure. No arbitrary business ceiling.
### Integration and migration
Inspect debtor/creditor consumers, posting sequence and Book authorization before signature freeze. Reconcile old projection with strict replay, report differences and quarantine corrupt records; never auto-adjust ledger to match old report. Read only committed events; concurrent writes after snapshot are excluded. Audit corrections via linked entries. Keep data local and scope-bound; diagnostics expose event reference only to authorized operators. Safe Rust, no I/O or global state in pure replay. Cancellation preserves last committed checkpoint; reporting failure cannot change ledger.
### Acceptance criteria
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

### Freeze gate
Resolve nested instructions, actual consumers, shared contracts and acceptance evidence before D4; explicit digest approval before D5. No runtime verification claimed.
