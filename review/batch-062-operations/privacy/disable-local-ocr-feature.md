# Disable local OCR feature

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-062-RECEIPT-CAPTURE-HANDOFF.md) · [Source trace](../../BATCH-062-SOURCE-TRACE.md).

**Scope and design owners:** [SECURITY-DESIGN.md](../../../rust/crates/domains/security/SECURITY-DESIGN.md) · [ACCESS-CONTROL-DESIGN.md](../../../rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md) · [MULTIMODAL_INTEGRATION.md](../../../rust/crates/platform/integrations/docs/MULTIMODAL_INTEGRATION.md)

**Typed input / prestate:** ReleaseFence, ExistingArtifactRefs, ReadGrant

**Decision / exact output:** No new OCR work, protected raw reads survive

**Qualification and no-effect condition:** No cloud retry or skipped access check

**Legacy compatibility:** Manual and legacy import stay available

## Acceptance cases

### B062-privacy-disable-local-ocr-feature-01: control

Run exact typed operation and compare artifact, field-level lineage, status and owner effect to the contract.

### B062-privacy-disable-local-ocr-feature-02: scope

Substitute different Book, employee, device, source page or currency despite same visible receipt total. No cross-scope match or output.

### B062-privacy-disable-local-ocr-feature-03: weak-proof

Replace source bytes by metadata, typed extracted field by confidence, or owner receipt by ACK or filename. Keep unqualified state.

### B062-privacy-disable-local-ocr-feature-04: amount-or-media-boundary

Use missing amount, ambiguous currency, one-minor-unit discrepancy, or out-of-policy dimensions as applicable. Never guess or infer source content.

### B062-privacy-disable-local-ocr-feature-05: identity

Replay a verified source and original command, then change the digest. Check no new expense or silent replacement.

### B062-privacy-disable-local-ocr-feature-06: interleaving

Race human correction with new extraction, reconnect or duplicate intake; preserve both admitted versions and original bytes.

### B062-privacy-disable-local-ocr-feature-07: durability

Interrupt before and after possible commit; resolve exact outcome and replay under original identity; never manufacture second expense.

### B062-privacy-disable-local-ocr-feature-08: compatibility

Capture legacy shape and manual intake independently, preserving aliases without upgrading any label into stronger proof.

### B062-privacy-disable-local-ocr-feature-09: owner-and-private-effects

Prove no unauthorized media access, egress, reimbursement, posting or tax determination caused by intake, OCR or review.
