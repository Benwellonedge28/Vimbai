# Ownership

This file owns the jurisdictions / determination module surface contract for Taxation `jurisdictions/determination`. The planned target `src/jurisdictions/determination/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 546.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Keep taxpayer identity, registration status, statutory context, approved rule edition and filing mandate separate. Preserve effective and publication dates with qualified source. Repository fixtures are not current tax rules. Missing or conflicting authority evidence cannot select a default jurisdiction or rate. Expose mapped local interfaces: `destination_jurisdiction.rs`, `economic_nexus.rs`, `jurisdiction_conflict.rs`, `jurisdiction_resolution.rs`, `place_of_supply.rs`, `residence_binding.rs`, `source_jurisdiction.rs`, `territorial_nexus.rs`. Importing them does not activate policy or perform an external action.

A supplied jurisdiction assessment records source scope, edition and status, never picks a default jurisdiction on missing evidence.

# Integration

```text
approved versioned rule sources and scoped authority references
   ↓
jurisdictions / determination module surface
   ↓
qualified determination context
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible jurisdictions / determination module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PackageUnqualified`, `AuthorityAmbiguous`, `RegistrationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxpayerId`, `AuthorityId`, `JurisdictionRef`, `EffectiveInterval`, `TaxPeriod`, `PackageEdition`, `EvidenceRef`, `ApplicabilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A record has two candidate jurisdiction references with no supplied determination; outcome remains unresolved.

Apply [A](../../../TAXATION-ACCEPTANCE-162.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
