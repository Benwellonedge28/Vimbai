# Dispatch scoped journal intent

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-062-RECEIPT-CAPTURE-HANDOFF.md) · [Source trace](../../BATCH-062-SOURCE-TRACE.md).

**Scope and design owners:** [expenses.rs.md](../../../rust/crates/domains/payables/src/expenses.rs.md) · [expense-model.md](../../../rust/crates/domains/payables/docs/architecture/expense-model.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md)

**Typed input / prestate:** PlanDigest, CurrentGuard, LedgerOpId

**Decision / exact output:** Owner-committed result or pending lookup

**Qualification and no-effect condition:** Only Ledger outcome establishes posting

**Legacy compatibility:** Legacy journal-shaped DTO is not evidence

## Acceptance cases

### B062-expense-dispatch-scoped-journal-intent-01: control

Run exact typed operation and compare artifact, field-level lineage, status and owner effect to the contract.

### B062-expense-dispatch-scoped-journal-intent-02: scope

Substitute different Book, employee, device, source page or currency despite same visible receipt total. No cross-scope match or output.

### B062-expense-dispatch-scoped-journal-intent-03: weak-proof

Replace source bytes by metadata, typed extracted field by confidence, or owner receipt by ACK or filename. Keep unqualified state.

### B062-expense-dispatch-scoped-journal-intent-04: amount-or-media-boundary

Use missing amount, ambiguous currency, one-minor-unit discrepancy, or out-of-policy dimensions as applicable. Never guess or infer source content.

### B062-expense-dispatch-scoped-journal-intent-05: identity

Replay a verified source and original command, then change the digest. Check no new expense or silent replacement.

### B062-expense-dispatch-scoped-journal-intent-06: interleaving

Race human correction with new extraction, reconnect or duplicate intake; preserve both admitted versions and original bytes.

### B062-expense-dispatch-scoped-journal-intent-07: durability

Interrupt before and after possible commit; resolve exact outcome and replay under original identity; never manufacture second expense.

### B062-expense-dispatch-scoped-journal-intent-08: compatibility

Capture legacy shape and manual intake independently, preserving aliases without upgrading any label into stronger proof.

### B062-expense-dispatch-scoped-journal-intent-09: owner-and-private-effects

Prove no unauthorized media access, egress, reimbursement, posting or tax determination caused by intake, OCR or review.
