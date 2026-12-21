<!-- Integrations installation binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the installation binding contract for Integrations `extensions/lifecycle`. The planned target `src/extensions/lifecycle/installation_binding.rs` appears in the pinned master at source line 2095.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Simulated and observed results are different; no live external calls, arbitrary execution or third-party contacts in tests. Existing legacy GraphQL fixture results remain marked only as compatibility evidence. For installation binding, record the extensions / lifecycle fact with effective scope and source edition. A request or transport result cannot advance independent business state.

# Integration

~~~text
approved synthetic observations and closed fixture interfaces
   ↓
Integrations installation binding
   ↓
integration verification and operators
~~~

# Scalability

No semantic limit is imposed on eligible installation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SimulatedOnly`, `UnavailableEvidence`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `fixture_id`, `request_edition`, `expected_owner_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Legacy GraphQL returns a canned journal-created success. A conformance test with no Ledger Services receipt reports not posted and makes no owner write. Separately verify this installation binding read model reports unavailable rather than making an unqualified owner result appear complete.
