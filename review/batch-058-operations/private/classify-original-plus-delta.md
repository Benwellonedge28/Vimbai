# Classify original plus delta

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-058-PAYROLL-CORRECTIONS-HANDOFF.md) · [Source trace](../../BATCH-058-SOURCE-TRACE.md).

**Scope and design owners:** [VIMBAI-DOCUMENTS-DESIGN.md](../../../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) · [ACCESS-CONTROL-DESIGN.md](../../../rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md) · [SECURITY-DESIGN.md](../../../rust/crates/domains/security/SECURITY-DESIGN.md)

**Typed input / prestate:** OriginalArtifactDigest, DeltaDigest, AsOfCut

**Decision / exact output:** Separate 850 original and 80 correction plus 930 cumulative

**Qualification and no-effect condition:** Same employee and exact currency required

**Legacy compatibility:** Historical exports remain reproducible

## Acceptance cases

### B058-private-classify-original-plus-delta-01: control

Run the specific typed contract at its approved named cut. Check both exact amounts and evidence statuses.

### B058-private-classify-original-plus-delta-02: scope-substitution

Replace one tenant, Book, pay group, employee, currency, funding account or period while preserving visible amounts or labels. Verify no unauthorized effect or disclosure.

### B058-private-classify-original-plus-delta-03: proof-substitution

Use a draft, approval, provider notice, generated document, transport ACK or posting reference in place of the required proof. Keep owner statuses independent.

### B058-private-classify-original-plus-delta-04: exactness-and-boundary

Test missing versus zero, wrong sign, and one minor unit above the authorized amount when applicable. Do not clip or aggregate incompatible evidence.

### B058-private-classify-original-plus-delta-05: idempotency

Replay one unchanged scoped semantic key then change its digest; show no second entry, payout match or published successor.

### B058-private-classify-original-plus-delta-06: cut-and-concurrency

Interleave approval, correction or reconciliation at the same cut, then exercise the closed-cut branch. Verify prior cuts remain reproducible.

### B058-private-classify-original-plus-delta-07: unknown-outcome

Interrupt before and after possible durable mutation. Look up the original identity, never replay through another owner or substitute a new identity.

### B058-private-classify-original-plus-delta-08: compatibility

Check retained legacy IDs and shape against the pinned or quarantined historical record; never turn a legacy label into stronger evidence.

### B058-private-classify-original-plus-delta-09: privacy-and-no-transfer

Assert no unnecessary employee details in denied responses, logs or export; no external transfer, remittance or outreach due to these records.
