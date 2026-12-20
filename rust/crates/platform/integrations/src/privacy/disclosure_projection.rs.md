<!-- Disclosure Projection; planned design only, no implementation claimed. -->

# Ownership

This file owns the disclosure projection contract for Integrations `privacy`. The pinned owner design declares `src/privacy/disclosure_projection.rs` at line 1836.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Exchange only explicitly permitted data to approved destinations, under current scope. Do not accept arbitrary commands or treat provider messages as instructions. For disclosure projection, record the privacy fact with effective scope and source edition. A request or transport result cannot advance independent business state.

# Integration

~~~text
approved provider binding and current Book policy
   ↓
Disclosure Projection
   ↓
safe data admission and redacted telemetry
~~~

# Scalability

No semantic limit is imposed on eligible disclosure projection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `DestinationUnapproved`, `DataScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `purpose_scope`, `decision_ref`, `provider_scope`, `policy_edition`, `minimal_fields`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two tenants have a shared provider label. A response scoped to tenant A cannot enter tenant B, and audit output reveals no other tenant record contents. At the disclosure projection boundary, verify that for disclosure projection, record the privacy fact with effective scope and source edition. Record unfinished coverage separately.
