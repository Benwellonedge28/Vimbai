# Confirm receipt currency

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-062-RECEIPT-CAPTURE-HANDOFF.md) · [Source trace](../../BATCH-062-SOURCE-TRACE.md).

**Scope and design owners:** [VIMBAI-DOCUMENTS-DESIGN.md](../../../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) · [MULTIMODAL_INTEGRATION.md](../../../rust/crates/domains/catalogue/docs/MULTIMODAL_INTEGRATION.md) · [MULTIMODAL_INTEGRATION.md](../../../rust/crates/domains/inventory/docs/MULTIMODAL_INTEGRATION.md)

**Typed input / prestate:** PrintedCurrency, BookScope, ReviewerDecision

**Decision / exact output:** Explicit USD in fixture

**Qualification and no-effect condition:** Currency symbol alone cannot resolve ambiguous currency

**Legacy compatibility:** Raw symbol retained

## Acceptance cases

### B062-review-confirm-receipt-currency-01: control

Run exact typed operation and compare artifact, field-level lineage, status and owner effect to the contract.

### B062-review-confirm-receipt-currency-02: scope

Substitute different Book, employee, device, source page or currency despite same visible receipt total. No cross-scope match or output.

### B062-review-confirm-receipt-currency-03: weak-proof

Replace source bytes by metadata, typed extracted field by confidence, or owner receipt by ACK or filename. Keep unqualified state.

### B062-review-confirm-receipt-currency-04: amount-or-media-boundary

Use missing amount, ambiguous currency, one-minor-unit discrepancy, or out-of-policy dimensions as applicable. Never guess or infer source content.

### B062-review-confirm-receipt-currency-05: identity

Replay a verified source and original command, then change the digest. Check no new expense or silent replacement.

### B062-review-confirm-receipt-currency-06: interleaving

Race human correction with new extraction, reconnect or duplicate intake; preserve both admitted versions and original bytes.

### B062-review-confirm-receipt-currency-07: durability

Interrupt before and after possible commit; resolve exact outcome and replay under original identity; never manufacture second expense.

### B062-review-confirm-receipt-currency-08: compatibility

Capture legacy shape and manual intake independently, preserving aliases without upgrading any label into stronger proof.

### B062-review-confirm-receipt-currency-09: owner-and-private-effects

Prove no unauthorized media access, egress, reimbursement, posting or tax determination caused by intake, OCR or review.
