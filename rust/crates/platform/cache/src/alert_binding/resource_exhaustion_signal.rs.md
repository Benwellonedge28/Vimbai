<!-- Resource exhaustion signal scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource exhaustion signal contract for Cache `alert_binding`. The pinned owner design declares `src/alert_binding/resource_exhaustion_signal.rs` at line 2603.

# Does not own

This file does not own provider actions, financial effects, delivery claims, or application mutations.

# Invariants

Cached balance, entitlement and alert resolution never establish owner state. Negative results require an explicit source basis, and search cannot leak protected presence after revocation. For resource exhaustion signal, isolate scope and workload, and enforce configured resource policy. Surface incomplete outcomes; coalesce only matching authorized requests and do not change owner records.

# Integration

~~~text
independently qualified semantic records and disclosure policy
   ↓
Resource exhaustion signal scoped evidence
   ↓
scoped consumers and owner evidence lookup
~~~

# Scalability

No semantic limit is imposed on eligible resource exhaustion signal work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `AccessRevoked`, `NegativeBasisUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `source_ref`, `policy_edition`, `projection_version`, `commit_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Zero available memory and two available CPU slots report exhaustion only for memory.
