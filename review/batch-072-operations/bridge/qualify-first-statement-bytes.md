# Qualify first statement bytes

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-072-BANK-STATEMENT-IMPORTS-HANDOFF.md) · [Source trace](../../BATCH-072-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md) · [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md)

**Typed input / prestate:** BookB1, AccountUSD, F1 digest, scoped authority

**Decision / exact output:** Immutable evidence with approved parser revision

**Qualification and no-effect condition:** Filename or edited preview not proof

**Legacy compatibility:** Keep original file and type

## Acceptance cases

### B072-bridge-qualify-first-statement-bytes-01: control

Run declared fixture and record exact date/currency/sign/amount, row IDs, coverage and independently scoped owner results.

### B072-bridge-qualify-first-statement-bytes-02: scope

Substitute another Book, native account, provider namespace, date role or currency with similar labels. No foreign match, access or disclosure.

### B072-bridge-qualify-first-statement-bytes-03: weak-proof

Replace statement bytes, coverage proof, bank observation or posted cashbook with a stub/read status, provider message, balance equality or draft.

### B072-bridge-qualify-first-statement-bytes-04: boundary

Use missing versus zero, malformed date, wrong sign or one minor-unit difference as applicable; never guess or rebalance.

### B072-bridge-qualify-first-statement-bytes-05: semantic-replay

Retry same identity/digest then altered digest at same revision; verify original result or explicit conflict, no duplicate row or overwrite.

### B072-bridge-qualify-first-statement-bytes-06: interleaving

Reorder overlapping artifacts, pending-to-posted successors, changed lines or coverage checkpoints; preserve qualified historical cuts.

### B072-bridge-qualify-first-statement-bytes-07: interruption

Interrupt before and after possible commit; recover by original scoped operation key, not new import or posting.

### B072-bridge-qualify-first-statement-bytes-08: legacy

Capture pinned feed dedup and fallback balance or matching behavior separately; do not upgrade it to qualified source proof.

### B072-bridge-qualify-first-statement-bytes-09: owner-isolation

Verify no inferred category, settlement, journal, income or expense caused by balance agreement or import.
