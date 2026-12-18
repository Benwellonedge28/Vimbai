# Restore encrypted originals

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-062-RECEIPT-CAPTURE-HANDOFF.md) · [Source trace](../../BATCH-062-SOURCE-TRACE.md).

**Scope and design owners:** [SECURITY-DESIGN.md](../../../rust/crates/domains/security/SECURITY-DESIGN.md) · [ACCESS-CONTROL-DESIGN.md](../../../rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md) · [MULTIMODAL_INTEGRATION.md](../../../rust/crates/platform/integrations/docs/MULTIMODAL_INTEGRATION.md)

**Typed input / prestate:** ArchiveDigest, BookKeyScope, EvidenceCut

**Decision / exact output:** Isolated authorized restore or explicit block

**Qualification and no-effect condition:** No upload, plaintext leak or permission resurrection

**Legacy compatibility:** Older encrypted archive metadata retained

## Acceptance cases

### B062-privacy-restore-encrypted-originals-01: control

Run exact typed operation and compare artifact, field-level lineage, status and owner effect to the contract.

### B062-privacy-restore-encrypted-originals-02: scope

Substitute different Book, employee, device, source page or currency despite same visible receipt total. No cross-scope match or output.

### B062-privacy-restore-encrypted-originals-03: weak-proof

Replace source bytes by metadata, typed extracted field by confidence, or owner receipt by ACK or filename. Keep unqualified state.

### B062-privacy-restore-encrypted-originals-04: amount-or-media-boundary

Use missing amount, ambiguous currency, one-minor-unit discrepancy, or out-of-policy dimensions as applicable. Never guess or infer source content.

### B062-privacy-restore-encrypted-originals-05: identity

Replay a verified source and original command, then change the digest. Check no new expense or silent replacement.

### B062-privacy-restore-encrypted-originals-06: interleaving

Race human correction with new extraction, reconnect or duplicate intake; preserve both admitted versions and original bytes.

### B062-privacy-restore-encrypted-originals-07: durability

Interrupt before and after possible commit; resolve exact outcome and replay under original identity; never manufacture second expense.

### B062-privacy-restore-encrypted-originals-08: compatibility

Capture legacy shape and manual intake independently, preserving aliases without upgrading any label into stronger proof.

### B062-privacy-restore-encrypted-originals-09: owner-and-private-effects

Prove no unauthorized media access, egress, reimbursement, posting or tax determination caused by intake, OCR or review.
