<!-- Data transfer policy contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the transfer policy contract for Data `sovereignty`. The planned target `src/sovereignty/transfer_policy.rs` appears in the pinned master at source line 505.

# Does not own

This file does not own domain source mutations, Accounting outcomes, access rights, legal determinations or writer activation; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

No unrestricted sharing, arbitrary actions or new cryptographic primitives. Apply current scoped policy to export, redacting hidden metadata and diagnostic references. For transfer policy, respect current verified Book scope and approved owner interface; avoid stale or broader disclosure. Data presence or a local process does not grant access.

# Integration

~~~text
scoped datasets and permitted evidence summaries
   ↓
Data transfer policy contract
   ↓
authorized export and verification
~~~

# Scalability

No semantic limit is imposed on eligible transfer policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `ProjectionIncomplete`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `projection_revision`, `audience_ref`, `retention_class`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A recipient is revoked after report generation; export and cached metadata are withheld while minimum authorized audit remains available. Verify the transfer policy result tracks its own scoped evidence; an unavailable owner result stays unresolved.
