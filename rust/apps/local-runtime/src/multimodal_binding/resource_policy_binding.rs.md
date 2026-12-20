<!-- Resource Policy Binding scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource policy binding contract for Local Runtime `multimodal_binding`. The pinned owner design declares `src/multimodal_binding/resource_policy_binding.rs` at line 1360.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Document capture, publication, delivery and ledger commit remain independent; local service may offer a draft without creating a posting or external notification. For resource policy binding, respect current verified Book scope and approved owner interface; avoid stale or broader disclosure. Data presence or a local process does not grant access.

# Integration

~~~text
approved evidence projection and qualified local source
   ↓
Resource Policy Binding scoped contract
   ↓
scoped handoff and presentation
~~~

# Scalability

No semantic limit is imposed on eligible resource policy binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProjectionDenied`, `DeliveryUnverified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `projection_ref`, `recipient_scope`, `delivery_status`, `effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An OCR proposal is locally saved after a receipt scan. It stays a draft when offline; no transfer, notification or journal is inferred. File-specific observation to verify: For resource policy binding, respect current verified Book scope and approved owner interface; avoid stale or broader disclosure. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.
