# Ownership

This file owns the provider trust contract for Reference Data `trust`. The planned target `src/trust/provider_trust.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 1017.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Validation, approval, activation and permission to redistribute are separate. Overrides have scope, reason and expiry without modifying upstream or historical originals. For provider trust, link the trust record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

Provider suitability is evaluated for the requested purpose; admission for local use does not imply eligibility to publish exports.

# Integration

```text
approved dataset change and current versioned governance decisions
   ↓
provider trust
   ↓
publication and qualified reader admission
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible provider trust work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActivationUnapproved`, `LicenceScopeDenied`, `OverrideExpired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_edition`, `approval_ref`, `licence_scope`, `override_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A registered provider has an admitted local-only package; evaluate the same provider and package for local use and export. Only local use passes; no export dispatch is produced.

Apply [R03](../../REFERENCE-DATA-ACCEPTANCE-170.md#r03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
