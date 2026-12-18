# Propose linked draft correction

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-062-RECEIPT-CAPTURE-HANDOFF.md) · [Source trace](../../BATCH-062-SOURCE-TRACE.md).

**Scope and design owners:** [capture.rs.md](../../../rust/crates/domains/multimodal/src/capture.rs.md) · [lib.rs.md](../../../rust/crates/domains/multimodal/src/lib.rs.md) · [MULTIMODAL_API.md](../../../rust/apps/api-server/docs/MULTIMODAL_API.md)

**Typed input / prestate:** ExistingDraftRef, CandidateCorrection, Scope

**Decision / exact output:** Proposed revision or blocked

**Qualification and no-effect condition:** Do not edit approved claim from OCR

**Legacy compatibility:** Original link retained

## Acceptance cases

### B062-capture-propose-linked-draft-correction-01: control

Run exact typed operation and compare artifact, field-level lineage, status and owner effect to the contract.

### B062-capture-propose-linked-draft-correction-02: scope

Substitute different Book, employee, device, source page or currency despite same visible receipt total. No cross-scope match or output.

### B062-capture-propose-linked-draft-correction-03: weak-proof

Replace source bytes by metadata, typed extracted field by confidence, or owner receipt by ACK or filename. Keep unqualified state.

### B062-capture-propose-linked-draft-correction-04: amount-or-media-boundary

Use missing amount, ambiguous currency, one-minor-unit discrepancy, or out-of-policy dimensions as applicable. Never guess or infer source content.

### B062-capture-propose-linked-draft-correction-05: identity

Replay a verified source and original command, then change the digest. Check no new expense or silent replacement.

### B062-capture-propose-linked-draft-correction-06: interleaving

Race human correction with new extraction, reconnect or duplicate intake; preserve both admitted versions and original bytes.

### B062-capture-propose-linked-draft-correction-07: durability

Interrupt before and after possible commit; resolve exact outcome and replay under original identity; never manufacture second expense.

### B062-capture-propose-linked-draft-correction-08: compatibility

Capture legacy shape and manual intake independently, preserving aliases without upgrading any label into stronger proof.

### B062-capture-propose-linked-draft-correction-09: owner-and-private-effects

Prove no unauthorized media access, egress, reimbursement, posting or tax determination caused by intake, OCR or review.
