# Verify postrestart media availability

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-062-RECEIPT-CAPTURE-HANDOFF.md) · [Source trace](../../BATCH-062-SOURCE-TRACE.md).

**Scope and design owners:** [multimodal_http.rs.md](../../../rust/apps/api-server/tests/multimodal_http.rs.md) · [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) · [DATA-DESIGN.md](../../../rust/crates/domains/data/DATA-DESIGN.md)

**Typed input / prestate:** CaptureRef, MediaDigest, KeyVersion

**Decision / exact output:** Same protected bytes or explicit missing state

**Qualification and no-effect condition:** No OCR against placeholder

**Legacy compatibility:** Retain old UI references

## Acceptance cases

### B062-qual-verify-postrestart-media-availability-01: control

Run exact typed operation and compare artifact, field-level lineage, status and owner effect to the contract.

### B062-qual-verify-postrestart-media-availability-02: scope

Substitute different Book, employee, device, source page or currency despite same visible receipt total. No cross-scope match or output.

### B062-qual-verify-postrestart-media-availability-03: weak-proof

Replace source bytes by metadata, typed extracted field by confidence, or owner receipt by ACK or filename. Keep unqualified state.

### B062-qual-verify-postrestart-media-availability-04: amount-or-media-boundary

Use missing amount, ambiguous currency, one-minor-unit discrepancy, or out-of-policy dimensions as applicable. Never guess or infer source content.

### B062-qual-verify-postrestart-media-availability-05: identity

Replay a verified source and original command, then change the digest. Check no new expense or silent replacement.

### B062-qual-verify-postrestart-media-availability-06: interleaving

Race human correction with new extraction, reconnect or duplicate intake; preserve both admitted versions and original bytes.

### B062-qual-verify-postrestart-media-availability-07: durability

Interrupt before and after possible commit; resolve exact outcome and replay under original identity; never manufacture second expense.

### B062-qual-verify-postrestart-media-availability-08: compatibility

Capture legacy shape and manual intake independently, preserving aliases without upgrading any label into stronger proof.

### B062-qual-verify-postrestart-media-availability-09: owner-and-private-effects

Prove no unauthorized media access, egress, reimbursement, posting or tax determination caused by intake, OCR or review.
