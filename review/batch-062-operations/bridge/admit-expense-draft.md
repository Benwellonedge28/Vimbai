# Admit expense draft

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-062-RECEIPT-CAPTURE-HANDOFF.md) · [Source trace](../../BATCH-062-SOURCE-TRACE.md).

**Scope and design owners:** [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) · [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md) · [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md)

**Typed input / prestate:** Reviewed fact set, Book B1, ExpectedRev, ConversionOp

**Decision / exact output:** One USD12.50 ExpenseDraftId

**Qualification and no-effect condition:** No pending claim, posting or payment implied

**Legacy compatibility:** Legacy pending claim path separate

## Acceptance cases

### B062-bridge-admit-expense-draft-01: control

Run exact typed operation and compare artifact, field-level lineage, status and owner effect to the contract.

### B062-bridge-admit-expense-draft-02: scope

Substitute different Book, employee, device, source page or currency despite same visible receipt total. No cross-scope match or output.

### B062-bridge-admit-expense-draft-03: weak-proof

Replace source bytes by metadata, typed extracted field by confidence, or owner receipt by ACK or filename. Keep unqualified state.

### B062-bridge-admit-expense-draft-04: amount-or-media-boundary

Use missing amount, ambiguous currency, one-minor-unit discrepancy, or out-of-policy dimensions as applicable. Never guess or infer source content.

### B062-bridge-admit-expense-draft-05: identity

Replay a verified source and original command, then change the digest. Check no new expense or silent replacement.

### B062-bridge-admit-expense-draft-06: interleaving

Race human correction with new extraction, reconnect or duplicate intake; preserve both admitted versions and original bytes.

### B062-bridge-admit-expense-draft-07: durability

Interrupt before and after possible commit; resolve exact outcome and replay under original identity; never manufacture second expense.

### B062-bridge-admit-expense-draft-08: compatibility

Capture legacy shape and manual intake independently, preserving aliases without upgrading any label into stronger proof.

### B062-bridge-admit-expense-draft-09: owner-and-private-effects

Prove no unauthorized media access, egress, reimbursement, posting or tax determination caused by intake, OCR or review.
