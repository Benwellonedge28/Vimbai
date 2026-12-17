# Match with Accounting independently

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-072-BANK-STATEMENT-IMPORTS-HANDOFF.md) · [Source trace](../../BATCH-072-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md) · [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md)

**Typed input / prestate:** Certified statement cut, posted cashbook cut, same scoped account

**Decision / exact output:** Scoped match or named residual

**Qualification and no-effect condition:** Cashbook draft or exact total alone not enough

**Legacy compatibility:** Legacy match shapes retained

## Acceptance cases

### B072-bridge-match-with-accounting-independently-01: control

Run declared fixture and record exact date/currency/sign/amount, row IDs, coverage and independently scoped owner results.

### B072-bridge-match-with-accounting-independently-02: scope

Substitute another Book, native account, provider namespace, date role or currency with similar labels. No foreign match, access or disclosure.

### B072-bridge-match-with-accounting-independently-03: weak-proof

Replace statement bytes, coverage proof, bank observation or posted cashbook with a stub/read status, provider message, balance equality or draft.

### B072-bridge-match-with-accounting-independently-04: boundary

Use missing versus zero, malformed date, wrong sign or one minor-unit difference as applicable; never guess or rebalance.

### B072-bridge-match-with-accounting-independently-05: semantic-replay

Retry same identity/digest then altered digest at same revision; verify original result or explicit conflict, no duplicate row or overwrite.

### B072-bridge-match-with-accounting-independently-06: interleaving

Reorder overlapping artifacts, pending-to-posted successors, changed lines or coverage checkpoints; preserve qualified historical cuts.

### B072-bridge-match-with-accounting-independently-07: interruption

Interrupt before and after possible commit; recover by original scoped operation key, not new import or posting.

### B072-bridge-match-with-accounting-independently-08: legacy

Capture pinned feed dedup and fallback balance or matching behavior separately; do not upgrade it to qualified source proof.

### B072-bridge-match-with-accounting-independently-09: owner-isolation

Verify no inferred category, settlement, journal, income or expense caused by balance agreement or import.
