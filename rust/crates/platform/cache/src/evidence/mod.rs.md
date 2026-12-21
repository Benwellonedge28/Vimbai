<!-- Src Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `administrative_evidence.rs`, `administrative_operation_binding.rs`, `admission_evidence.rs`, `audit_publication_binding.rs`, `corruption_evidence.rs`, `entry_provenance.rs`, `evidence_manifest.rs`, `generation_evidence.rs`, `invalidation_evidence.rs`, `invalidation_evidence_binding.rs`, `policy_change_binding.rs`, `security_evidence.rs`, `security_incident_binding.rs`, `source_provenance.rs`. The pinned owner design declares `src/evidence/mod.rs` at line 2631.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Cached balance, entitlement and alert resolution never establish owner state. Negative results require an explicit source basis, and search cannot leak protected presence after revocation. Expose the mapped local interfaces: `administrative_evidence.rs`, `administrative_operation_binding.rs`, `admission_evidence.rs`, `audit_publication_binding.rs`, `corruption_evidence.rs`, `entry_provenance.rs`, `evidence_manifest.rs`, `generation_evidence.rs`, `invalidation_evidence.rs`, `invalidation_evidence_binding.rs`, `policy_change_binding.rs`, `security_evidence.rs`, `security_incident_binding.rs`, `source_provenance.rs`. Importing the module performs no cache population, authoritative write or reference activation. Expose each previously verified child interface only in its declared role: `administrative_evidence.rs`, `administrative_operation_binding.rs`, `admission_evidence.rs`, `audit_publication_binding.rs`, `corruption_evidence.rs`, `entry_provenance.rs`, `evidence_manifest.rs`, `generation_evidence.rs`, `invalidation_evidence.rs`, `invalidation_evidence_binding.rs`, `policy_change_binding.rs`, `security_evidence.rs`, `security_incident_binding.rs`, `source_provenance.rs`. Importing the group dispatches no work.

# Integration

~~~text
independently qualified semantic records and disclosure policy
   ↓
Src Evidence module boundary
   ↓
scoped consumers and owner evidence lookup
~~~

# Scalability

No semantic limit is imposed on eligible evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `AccessRevoked`, `NegativeBasisUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `source_ref`, `policy_edition`, `projection_version`, `commit_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A cached paid or entitled label remains after owner revocation. Refuse protected action and read; a lookup for confirmed settlement uses owner records, not cache. In a synthetic composition fixture, import each previously qualified child (`administrative_evidence.rs`, `administrative_operation_binding.rs`, `admission_evidence.rs`, `audit_publication_binding.rs`, `corruption_evidence.rs`, `entry_provenance.rs`, `evidence_manifest.rs`, `generation_evidence.rs`, `invalidation_evidence.rs`, `invalidation_evidence_binding.rs`, `policy_change_binding.rs`, `security_evidence.rs`, `security_incident_binding.rs`, `source_provenance.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
