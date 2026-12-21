# Ownership

This file owns the source trust contract for Reference Data `trust`. The planned target `src/trust/source_trust.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 1016.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Validation, approval, activation and permission to redistribute are separate. Overrides have scope, reason and expiry without modifying upstream or historical originals. For source trust, link the trust record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

Source authority is scoped by source identity and requested use rather than inheriting broader terms from a sibling source of the same provider.

# Integration

```text
approved dataset change and current versioned governance decisions
   ↓
source trust
   ↓
publication and qualified reader admission
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible source trust work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActivationUnapproved`, `LicenceScopeDenied`, `OverrideExpired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_edition`, `approval_ref`, `licence_scope`, `override_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Give source S1 local-only terms and source S2 export permission on the same provider. Export using S1 is denied even though S2 has permission; no S1 records appear in output.

Apply [R03](../../REFERENCE-DATA-ACCEPTANCE-170.md#r03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
