# Read original bytes independently

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-062-RECEIPT-CAPTURE-HANDOFF.md) · [Source trace](../../BATCH-062-SOURCE-TRACE.md).

**Scope and design owners:** [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) · [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md) · [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md)

**Typed input / prestate:** OriginalReceiptRef, ExpectedDigest, scoped grant

**Decision / exact output:** Verified source bytes

**Qualification and no-effect condition:** Metadata alone is not the original image

**Legacy compatibility:** Prior metadata remains visible under policy

## Acceptance cases

### B062-bridge-read-original-bytes-independently-01: control

Run exact typed operation and compare artifact, field-level lineage, status and owner effect to the contract.

### B062-bridge-read-original-bytes-independently-02: scope

Substitute different Book, employee, device, source page or currency despite same visible receipt total. No cross-scope match or output.

### B062-bridge-read-original-bytes-independently-03: weak-proof

Replace source bytes by metadata, typed extracted field by confidence, or owner receipt by ACK or filename. Keep unqualified state.

### B062-bridge-read-original-bytes-independently-04: amount-or-media-boundary

Use missing amount, ambiguous currency, one-minor-unit discrepancy, or out-of-policy dimensions as applicable. Never guess or infer source content.

### B062-bridge-read-original-bytes-independently-05: identity

Replay a verified source and original command, then change the digest. Check no new expense or silent replacement.

### B062-bridge-read-original-bytes-independently-06: interleaving

Race human correction with new extraction, reconnect or duplicate intake; preserve both admitted versions and original bytes.

### B062-bridge-read-original-bytes-independently-07: durability

Interrupt before and after possible commit; resolve exact outcome and replay under original identity; never manufacture second expense.

### B062-bridge-read-original-bytes-independently-08: compatibility

Capture legacy shape and manual intake independently, preserving aliases without upgrading any label into stronger proof.

### B062-bridge-read-original-bytes-independently-09: owner-and-private-effects

Prove no unauthorized media access, egress, reimbursement, posting or tax determination caused by intake, OCR or review.
