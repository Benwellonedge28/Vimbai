# Restore lineage and balances

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-072-BANK-STATEMENT-IMPORTS-HANDOFF.md) · [Source trace](../../BATCH-072-SOURCE-TRACE.md).

**Scope and design owners:** [bank_feed.rs.md](../../../rust/crates/domains/banking/src/bank_feed.rs.md) · [CONTINUOUS-RECONCILIATION.md](../../../rust/crates/domains/banking/docs/CONTINUOUS-RECONCILIATION.md) · [RECONCILIATION-MATHEMATICS.md](../../../rust/crates/domains/banking/docs/RECONCILIATION-MATHEMATICS.md)

**Typed input / prestate:** Archive byte digest, HistoricalHeads, ReceiptIndex

**Decision / exact output:** Isolated USD110 era replay with pending repairs separate

**Qualification and no-effect condition:** No live pull or outbound actions

**Legacy compatibility:** Old certified digest preserved

## Acceptance cases

### B072-repair-restore-lineage-and-balances-01: control

Run declared fixture and record exact date/currency/sign/amount, row IDs, coverage and independently scoped owner results.

### B072-repair-restore-lineage-and-balances-02: scope

Substitute another Book, native account, provider namespace, date role or currency with similar labels. No foreign match, access or disclosure.

### B072-repair-restore-lineage-and-balances-03: weak-proof

Replace statement bytes, coverage proof, bank observation or posted cashbook with a stub/read status, provider message, balance equality or draft.

### B072-repair-restore-lineage-and-balances-04: boundary

Use missing versus zero, malformed date, wrong sign or one minor-unit difference as applicable; never guess or rebalance.

### B072-repair-restore-lineage-and-balances-05: semantic-replay

Retry same identity/digest then altered digest at same revision; verify original result or explicit conflict, no duplicate row or overwrite.

### B072-repair-restore-lineage-and-balances-06: interleaving

Reorder overlapping artifacts, pending-to-posted successors, changed lines or coverage checkpoints; preserve qualified historical cuts.

### B072-repair-restore-lineage-and-balances-07: interruption

Interrupt before and after possible commit; recover by original scoped operation key, not new import or posting.

### B072-repair-restore-lineage-and-balances-08: legacy

Capture pinned feed dedup and fallback balance or matching behavior separately; do not upgrade it to qualified source proof.

### B072-repair-restore-lineage-and-balances-09: owner-isolation

Verify no inferred category, settlement, journal, income or expense caused by balance agreement or import.
