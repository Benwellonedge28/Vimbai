# Recheck late amended statement

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-072-BANK-STATEMENT-IMPORTS-HANDOFF.md) · [Source trace](../../BATCH-072-SOURCE-TRACE.md).

**Scope and design owners:** [bank_reconciliation.rs.md](../../../rust/crates/domains/accounting/src/bank_reconciliation.rs.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** OriginalD2 SuccessorRevision ExactCut

**Decision / exact output:** Re-review successor or quarantine

**Qualification and no-effect condition:** Do not edit earlier certified reconciliation

**Legacy compatibility:** Keep original statements available

## Acceptance cases

### B072-recon-recheck-late-amended-statement-01: control

Run declared fixture and record exact date/currency/sign/amount, row IDs, coverage and independently scoped owner results.

### B072-recon-recheck-late-amended-statement-02: scope

Substitute another Book, native account, provider namespace, date role or currency with similar labels. No foreign match, access or disclosure.

### B072-recon-recheck-late-amended-statement-03: weak-proof

Replace statement bytes, coverage proof, bank observation or posted cashbook with a stub/read status, provider message, balance equality or draft.

### B072-recon-recheck-late-amended-statement-04: boundary

Use missing versus zero, malformed date, wrong sign or one minor-unit difference as applicable; never guess or rebalance.

### B072-recon-recheck-late-amended-statement-05: semantic-replay

Retry same identity/digest then altered digest at same revision; verify original result or explicit conflict, no duplicate row or overwrite.

### B072-recon-recheck-late-amended-statement-06: interleaving

Reorder overlapping artifacts, pending-to-posted successors, changed lines or coverage checkpoints; preserve qualified historical cuts.

### B072-recon-recheck-late-amended-statement-07: interruption

Interrupt before and after possible commit; recover by original scoped operation key, not new import or posting.

### B072-recon-recheck-late-amended-statement-08: legacy

Capture pinned feed dedup and fallback balance or matching behavior separately; do not upgrade it to qualified source proof.

### B072-recon-recheck-late-amended-statement-09: owner-isolation

Verify no inferred category, settlement, journal, income or expense caused by balance agreement or import.
