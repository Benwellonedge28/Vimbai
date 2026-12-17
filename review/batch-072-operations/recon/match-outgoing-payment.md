# Match outgoing payment

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-072-BANK-STATEMENT-IMPORTS-HANDOFF.md) · [Source trace](../../BATCH-072-SOURCE-TRACE.md).

**Scope and design owners:** [bank_reconciliation.rs.md](../../../rust/crates/domains/accounting/src/bank_reconciliation.rs.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** BankDebit12 PostedCashbookCredit12 StableLineage

**Decision / exact output:** One admitted active edge

**Qualification and no-effect condition:** Replay overlapping artifact cannot consume new capacity

**Legacy compatibility:** Keep source references

## Acceptance cases

### B072-recon-match-outgoing-payment-01: control

Run declared fixture and record exact date/currency/sign/amount, row IDs, coverage and independently scoped owner results.

### B072-recon-match-outgoing-payment-02: scope

Substitute another Book, native account, provider namespace, date role or currency with similar labels. No foreign match, access or disclosure.

### B072-recon-match-outgoing-payment-03: weak-proof

Replace statement bytes, coverage proof, bank observation or posted cashbook with a stub/read status, provider message, balance equality or draft.

### B072-recon-match-outgoing-payment-04: boundary

Use missing versus zero, malformed date, wrong sign or one minor-unit difference as applicable; never guess or rebalance.

### B072-recon-match-outgoing-payment-05: semantic-replay

Retry same identity/digest then altered digest at same revision; verify original result or explicit conflict, no duplicate row or overwrite.

### B072-recon-match-outgoing-payment-06: interleaving

Reorder overlapping artifacts, pending-to-posted successors, changed lines or coverage checkpoints; preserve qualified historical cuts.

### B072-recon-match-outgoing-payment-07: interruption

Interrupt before and after possible commit; recover by original scoped operation key, not new import or posting.

### B072-recon-match-outgoing-payment-08: legacy

Capture pinned feed dedup and fallback balance or matching behavior separately; do not upgrade it to qualified source proof.

### B072-recon-match-outgoing-payment-09: owner-isolation

Verify no inferred category, settlement, journal, income or expense caused by balance agreement or import.
