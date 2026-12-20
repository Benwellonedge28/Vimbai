<!-- Coherence failure signal scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the coherence failure signal contract for Cache `alert_binding`. The pinned owner design declares `src/alert_binding/coherence_failure_signal.rs` at line 2601.

# Does not own

This file does not own provider actions, financial effects, delivery claims, or application mutations.

# Invariants

Cached balance, entitlement and alert resolution never establish owner state. Negative results require an explicit source basis, and search cannot leak protected presence after revocation. For coherence failure signal, link the alert binding record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

# Integration

~~~text
independently qualified semantic records and disclosure policy
   ↓
Coherence failure signal scoped evidence
   ↓
scoped consumers and owner evidence lookup
~~~

# Scalability

No semantic limit is imposed on eligible coherence failure signal work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `AccessRevoked`, `NegativeBasisUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `source_ref`, `policy_edition`, `projection_version`, `commit_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Local cut 8 versus owner cut 9 gives incompatible cuts and no write or outage claim.
