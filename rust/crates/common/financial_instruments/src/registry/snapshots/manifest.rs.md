<!-- Financial_Instruments manifest contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the manifest contract in Financial Instruments `registry/snapshots`. Planned Rust target: `src/registry/snapshots/manifest.rs`. See pinned Financial Instruments design at source line 424. This is not an implemented target at the pin.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

List exact covered source references and distinguish structural integrity from qualifications. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Validated immutable instrument definitions
   ↓
Financial_Instruments manifest contract
   ↓
Snapshot publication and history
~~~

# Scalability

No semantic limit is imposed on valid registry/snapshots records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by scope/namespace, snapshot edition and stable scoped key. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate staged snapshot off live state; activate atomically and never reapply uncertain operation by new ID.

# Errors

Use typed SnapshotInvalid / ConflictingOverlay / CoverageMissing / ActivationBlocked outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `snapshot_ref`, `parent_ref`, `edition`, `coverage`, `manifest_ref`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Scoped overlay and atomic registry activation (NotRun).** A scoped Book overlay supplies a display alias but cannot override verified issuer, maturity or broad permissions. Stage snapshot with same row count but wrong underlying mapping; reject activation. Re-run with approved complete mapping and simulated lost reply; original activation resolves once, old readers retain pinned snapshot. Verify the manifest result tracks its own scoped evidence; an unavailable owner result stays unresolved.
