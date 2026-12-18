# Isolate reconciliation authority

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-072-BANK-STATEMENT-IMPORTS-HANDOFF.md) · [Source trace](../../BATCH-072-SOURCE-TRACE.md).

**Scope and design owners:** [BANK-STATEMENTS.md](../../../rust/crates/domains/banking/docs/BANK-STATEMENTS.md) · [BANK-FEEDS.md](../../../rust/crates/domains/banking/docs/BANK-FEEDS.md) · [IMPORT_RECORDS.md](../../../rust/crates/platform/integrations/docs/operations/IMPORT_RECORDS.md)

**Typed input / prestate:** ObservedStatementCut, CashbookCut, MatchEvidence

**Decision / exact output:** Evidence eligible for separate Accounting decision

**Qualification and no-effect condition:** No automatic posting or paid state

**Legacy compatibility:** Old labels remain

## Acceptance cases

### B072-overlap-isolate-reconciliation-authority-01: control

Run declared fixture and record exact date/currency/sign/amount, row IDs, coverage and independently scoped owner results.

### B072-overlap-isolate-reconciliation-authority-02: scope

Substitute another Book, native account, provider namespace, date role or currency with similar labels. No foreign match, access or disclosure.

### B072-overlap-isolate-reconciliation-authority-03: weak-proof

Replace statement bytes, coverage proof, bank observation or posted cashbook with a stub/read status, provider message, balance equality or draft.

### B072-overlap-isolate-reconciliation-authority-04: boundary

Use missing versus zero, malformed date, wrong sign or one minor-unit difference as applicable; never guess or rebalance.

### B072-overlap-isolate-reconciliation-authority-05: semantic-replay

Retry same identity/digest then altered digest at same revision; verify original result or explicit conflict, no duplicate row or overwrite.

### B072-overlap-isolate-reconciliation-authority-06: interleaving

Reorder overlapping artifacts, pending-to-posted successors, changed lines or coverage checkpoints; preserve qualified historical cuts.

### B072-overlap-isolate-reconciliation-authority-07: interruption

Interrupt before and after possible commit; recover by original scoped operation key, not new import or posting.

### B072-overlap-isolate-reconciliation-authority-08: legacy

Capture pinned feed dedup and fallback balance or matching behavior separately; do not upgrade it to qualified source proof.

### B072-overlap-isolate-reconciliation-authority-09: owner-isolation

Verify no inferred category, settlement, journal, income or expense caused by balance agreement or import.
