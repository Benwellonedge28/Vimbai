# Flag missing day

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-072-BANK-STATEMENT-IMPORTS-HANDOFF.md) · [Source trace](../../BATCH-072-SOURCE-TRACE.md).

**Scope and design owners:** [BANK-STATEMENTS.md](../../../rust/crates/domains/banking/docs/BANK-STATEMENTS.md) · [BANK-FEEDS.md](../../../rust/crates/domains/banking/docs/BANK-FEEDS.md) · [IMPORT_RECORDS.md](../../../rust/crates/platform/integrations/docs/operations/IMPORT_RECORDS.md)

**Typed input / prestate:** CoverageD1D3, UncoveredD2

**Decision / exact output:** Coverage gap with unresolved status

**Qualification and no-effect condition:** An absent row is not a documented empty day

**Legacy compatibility:** Keep present rows

## Acceptance cases

### B072-overlap-flag-missing-day-01: control

Run declared fixture and record exact date/currency/sign/amount, row IDs, coverage and independently scoped owner results.

### B072-overlap-flag-missing-day-02: scope

Substitute another Book, native account, provider namespace, date role or currency with similar labels. No foreign match, access or disclosure.

### B072-overlap-flag-missing-day-03: weak-proof

Replace statement bytes, coverage proof, bank observation or posted cashbook with a stub/read status, provider message, balance equality or draft.

### B072-overlap-flag-missing-day-04: boundary

Use missing versus zero, malformed date, wrong sign or one minor-unit difference as applicable; never guess or rebalance.

### B072-overlap-flag-missing-day-05: semantic-replay

Retry same identity/digest then altered digest at same revision; verify original result or explicit conflict, no duplicate row or overwrite.

### B072-overlap-flag-missing-day-06: interleaving

Reorder overlapping artifacts, pending-to-posted successors, changed lines or coverage checkpoints; preserve qualified historical cuts.

### B072-overlap-flag-missing-day-07: interruption

Interrupt before and after possible commit; recover by original scoped operation key, not new import or posting.

### B072-overlap-flag-missing-day-08: legacy

Capture pinned feed dedup and fallback balance or matching behavior separately; do not upgrade it to qualified source proof.

### B072-overlap-flag-missing-day-09: owner-isolation

Verify no inferred category, settlement, journal, income or expense caused by balance agreement or import.
