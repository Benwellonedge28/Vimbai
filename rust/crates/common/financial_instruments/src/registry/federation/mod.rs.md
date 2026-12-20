<!-- Src Registry Federation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `conflict.rs`, `namespace_authority.rs`, `reconciliation.rs`, `registry_identity.rs`, `registry_reference.rs`. The pinned owner design declares `src/registry/federation/mod.rs` at line 433.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `conflict`, `namespace_authority`, `reconciliation`, `registry_identity`, `registry_reference`. Resolve individual prerequisite evidence before qualified interpretation. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent. Verify the declared composition of these previously qualified child contracts: `conflict.rs`, `namespace_authority.rs`, `reconciliation.rs`, `registry_identity.rs`, `registry_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved federation metadata and publisher snapshots
   ↓
Src Registry Federation interface composition
   ↓
Instrument federation reconciliation
~~~

# Scalability

No semantic limit is imposed on valid registry/federation records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by scope/namespace, snapshot edition and stable scoped key. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate staged snapshot off live state; activate atomically and never reapply uncertain operation by new ID.

# Errors

Use typed SnapshotInvalid / ConflictingOverlay / CoverageMissing / ActivationBlocked outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `registry_ref`, `namespace`, `authority_ref`, `snapshot_ref`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Scoped overlay and atomic registry activation (NotRun). A scoped Book overlay supplies a display alias but cannot override verified issuer, maturity or broad permissions. Stage snapshot with same row count but wrong underlying mapping; reject activation. Re-run with approved complete mapping and simulated lost reply; original activation resolves once, old readers retain pinned snapshot. For this module, compare closure over `conflict.rs`, `namespace_authority.rs`, `reconciliation.rs`, `registry_identity.rs`, `registry_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
