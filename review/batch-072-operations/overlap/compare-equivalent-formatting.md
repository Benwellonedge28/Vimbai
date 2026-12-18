# Compare equivalent formatting

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-072-BANK-STATEMENT-IMPORTS-HANDOFF.md) · [Source trace](../../BATCH-072-SOURCE-TRACE.md).

**Scope and design owners:** [BANK-STATEMENTS.md](../../../rust/crates/domains/banking/docs/BANK-STATEMENTS.md) · [BANK-FEEDS.md](../../../rust/crates/domains/banking/docs/BANK-FEEDS.md) · [IMPORT_RECORDS.md](../../../rust/crates/platform/integrations/docs/operations/IMPORT_RECORDS.md)

**Typed input / prestate:** NativeIdD2, Canonical USD12 debit, differing raw lexeme

**Decision / exact output:** Same observation if exact semantics match

**Qualification and no-effect condition:** Preserve raw bytes separately

**Legacy compatibility:** No normalization overwrite

## Acceptance cases

### B072-overlap-compare-equivalent-formatting-01: control

Run declared fixture and record exact date/currency/sign/amount, row IDs, coverage and independently scoped owner results.

### B072-overlap-compare-equivalent-formatting-02: scope

Substitute another Book, native account, provider namespace, date role or currency with similar labels. No foreign match, access or disclosure.

### B072-overlap-compare-equivalent-formatting-03: weak-proof

Replace statement bytes, coverage proof, bank observation or posted cashbook with a stub/read status, provider message, balance equality or draft.

### B072-overlap-compare-equivalent-formatting-04: boundary

Use missing versus zero, malformed date, wrong sign or one minor-unit difference as applicable; never guess or rebalance.

### B072-overlap-compare-equivalent-formatting-05: semantic-replay

Retry same identity/digest then altered digest at same revision; verify original result or explicit conflict, no duplicate row or overwrite.

### B072-overlap-compare-equivalent-formatting-06: interleaving

Reorder overlapping artifacts, pending-to-posted successors, changed lines or coverage checkpoints; preserve qualified historical cuts.

### B072-overlap-compare-equivalent-formatting-07: interruption

Interrupt before and after possible commit; recover by original scoped operation key, not new import or posting.

### B072-overlap-compare-equivalent-formatting-08: legacy

Capture pinned feed dedup and fallback balance or matching behavior separately; do not upgrade it to qualified source proof.

### B072-overlap-compare-equivalent-formatting-09: owner-isolation

Verify no inferred category, settlement, journal, income or expense caused by balance agreement or import.
