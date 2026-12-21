<!-- Resource Requirements scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource requirements contract for Integrations `extensions/isolation`. The pinned owner design declares `src/extensions/isolation/resource_requirements.rs` at line 2106.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Simulated and observed results are different; no live external calls, arbitrary execution or third-party contacts in tests. Existing legacy GraphQL fixture results remain marked only as compatibility evidence. For resource requirements, use scoped operational bounds and sanitized observations; preserve durable work and report incomplete processing explicitly.

# Integration

~~~text
approved synthetic observations and closed fixture interfaces
   ↓
Resource Requirements scoped contract
   ↓
integration verification and operators
~~~

# Scalability

No semantic limit is imposed on eligible resource requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SimulatedOnly`, `UnavailableEvidence`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `fixture_id`, `request_edition`, `expected_owner_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Legacy GraphQL returns a canned journal-created success. A conformance test with no Ledger Services receipt reports not posted and makes no owner write. File-specific observation to verify: For resource requirements, use scoped operational bounds and sanitized observations; preserve durable work and report incomplete processing explicitly. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.
