# Use correct overlap boundary

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-072-BANK-STATEMENT-IMPORTS-HANDOFF.md) · [Source trace](../../BATCH-072-SOURCE-TRACE.md).

**Scope and design owners:** [IMPORT-ARCHITECTURE.md](../../../rust/crates/domains/banking/docs/IMPORT-ARCHITECTURE.md) · [IMPORT.md](../../../rust/crates/platform/integrations/docs/IMPORT.md) · [service_bank_feed.rs.md](../../../rust/apps/api-server/src/service_bank_feed.rs.md)

**Typed input / prestate:** After-D2 opening118, duplicate D2, new D3−8

**Decision / exact output:** Close110 counting only new effect

**Qualification and no-effect condition:** If starting before D2 use compatible earlier opening; do not mix bases

**Legacy compatibility:** Preserve all endpoint meanings

## Acceptance cases

### B072-parse-use-correct-overlap-boundary-01: control

Run declared fixture and record exact date/currency/sign/amount, row IDs, coverage and independently scoped owner results.

### B072-parse-use-correct-overlap-boundary-02: scope

Substitute another Book, native account, provider namespace, date role or currency with similar labels. No foreign match, access or disclosure.

### B072-parse-use-correct-overlap-boundary-03: weak-proof

Replace statement bytes, coverage proof, bank observation or posted cashbook with a stub/read status, provider message, balance equality or draft.

### B072-parse-use-correct-overlap-boundary-04: boundary

Use missing versus zero, malformed date, wrong sign or one minor-unit difference as applicable; never guess or rebalance.

### B072-parse-use-correct-overlap-boundary-05: semantic-replay

Retry same identity/digest then altered digest at same revision; verify original result or explicit conflict, no duplicate row or overwrite.

### B072-parse-use-correct-overlap-boundary-06: interleaving

Reorder overlapping artifacts, pending-to-posted successors, changed lines or coverage checkpoints; preserve qualified historical cuts.

### B072-parse-use-correct-overlap-boundary-07: interruption

Interrupt before and after possible commit; recover by original scoped operation key, not new import or posting.

### B072-parse-use-correct-overlap-boundary-08: legacy

Capture pinned feed dedup and fallback balance or matching behavior separately; do not upgrade it to qualified source proof.

### B072-parse-use-correct-overlap-boundary-09: owner-isolation

Verify no inferred category, settlement, journal, income or expense caused by balance agreement or import.
