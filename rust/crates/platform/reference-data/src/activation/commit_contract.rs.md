# Ownership

This file owns the commit contract contract for Reference Data `activation`. The planned target `src/activation/commit_contract.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at pinned source line 1420.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Validation, approval, activation and permission to redistribute are separate. Overrides have scope, reason and expiry without modifying upstream or historical originals. For commit contract, link the activation record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

Commit active edition and associated authoritative activation outcome atomically with revision precondition; lost reply retains original operation identity.

# Integration

```text
approved dataset change and current versioned governance decisions
   ↓
commit contract
   ↓
publication and qualified reader admission
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible commit contract work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActivationUnapproved`, `LicenceScopeDenied`, `OverrideExpired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_edition`, `approval_ref`, `licence_scope`, `override_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Activate R2 from expected R1 and lose reply. Lookup original operation and verify R2 plus receipt once, without a second activation or R3 side effect.

Original acceptance context: Apply [R03](../../REFERENCE-DATA-ACCEPTANCE-170.md#r03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
