# Pause correction admission

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-072-BANK-STATEMENT-IMPORTS-HANDOFF.md) · [Source trace](../../BATCH-072-SOURCE-TRACE.md).

**Scope and design owners:** [bank_feed.rs.md](../../../rust/crates/domains/banking/src/bank_feed.rs.md) · [CONTINUOUS-RECONCILIATION.md](../../../rust/crates/domains/banking/docs/CONTINUOUS-RECONCILIATION.md) · [RECONCILIATION-MATHEMATICS.md](../../../rust/crates/domains/banking/docs/RECONCILIATION-MATHEMATICS.md)

**Typed input / prestate:** Feature fence, ApprovedReader, ActiveResults

**Decision / exact output:** Stop new mutations; preserve authorized history and lookup

**Qualification and no-effect condition:** No legacy fallback around qualification

**Legacy compatibility:** Original streams intact

## Acceptance cases

### B072-repair-pause-correction-admission-01: control

Run declared fixture and record exact date/currency/sign/amount, row IDs, coverage and independently scoped owner results.

### B072-repair-pause-correction-admission-02: scope

Substitute another Book, native account, provider namespace, date role or currency with similar labels. No foreign match, access or disclosure.

### B072-repair-pause-correction-admission-03: weak-proof

Replace statement bytes, coverage proof, bank observation or posted cashbook with a stub/read status, provider message, balance equality or draft.

### B072-repair-pause-correction-admission-04: boundary

Use missing versus zero, malformed date, wrong sign or one minor-unit difference as applicable; never guess or rebalance.

### B072-repair-pause-correction-admission-05: semantic-replay

Retry same identity/digest then altered digest at same revision; verify original result or explicit conflict, no duplicate row or overwrite.

### B072-repair-pause-correction-admission-06: interleaving

Reorder overlapping artifacts, pending-to-posted successors, changed lines or coverage checkpoints; preserve qualified historical cuts.

### B072-repair-pause-correction-admission-07: interruption

Interrupt before and after possible commit; recover by original scoped operation key, not new import or posting.

### B072-repair-pause-correction-admission-08: legacy

Capture pinned feed dedup and fallback balance or matching behavior separately; do not upgrade it to qualified source proof.

### B072-repair-pause-correction-admission-09: owner-isolation

Verify no inferred category, settlement, journal, income or expense caused by balance agreement or import.
