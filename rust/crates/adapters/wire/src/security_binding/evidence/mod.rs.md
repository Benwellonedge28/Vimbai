<!-- Src Security Binding Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `authority_evidence_binding.rs`, `evidence_representation_verification.rs`, `security_evidence_binding.rs`. The pinned owner design declares `src/security_binding/evidence/mod.rs` at line 1781.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Candidate data never becomes an approved document or posted entry by serialization. Use approved library binding and explicit projection; no exposure of unauthorized contents or metadata. Expose only the mapped local interfaces: `authority_evidence_binding.rs`, `evidence_representation_verification.rs`, `security_evidence_binding.rs`. Importing starts neither processing nor financial effects. Expose each previously verified child interface only in its declared role: `authority_evidence_binding.rs`, `evidence_representation_verification.rs`, `security_evidence_binding.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified extraction references, presentation rules and destination policy
   ↓
Src Security Binding Evidence module boundary
   ↓
authorized Review and reporting readers
~~~

# Scalability

No semantic limit is imposed on eligible security binding / evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AccessDenied`, `SourceStale`, `UnqualifiedExtraction`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `extraction_revision`, `projection_ref`, `access_revision`, `evidence_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Export a redacted receipt to an authorized reader, excluding private hidden fields. Correcting the original invalidates any approval bound to the prior extraction edition. In a synthetic composition fixture, import each previously qualified child (`authority_evidence_binding.rs`, `evidence_representation_verification.rs`, `security_evidence_binding.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
