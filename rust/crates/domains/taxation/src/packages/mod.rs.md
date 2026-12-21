# Ownership

This file owns the packages module surface contract for Taxation `packages`. The planned target `src/packages/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 2599.

Exact planned placement: [pinned master](../../TAXATION-DESIGN.md) at source line 2599; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Keep taxpayer identity, registration status, statutory context, approved rule edition and filing mandate separate. Preserve effective and publication dates with qualified source. Repository fixtures are not current tax rules. Missing or conflicting authority evidence cannot select a default jurisdiction or rate. Expose mapped local interfaces: `lifecycle/`, `package_dependency.rs`, `package_manifest.rs`, `package_version.rs`, `tax_package.rs`, `validation/`. Importing them does not activate policy or perform an external action.

Reconciliation rule: Package records maintain manifest, dependency identifiers and package version separately from observed or independently qualified publication. Direct child contracts: `package_dependency.rs`, `package_manifest.rs`, `package_version.rs`, `tax_package.rs`.

# Integration

```text
approved versioned rule sources and scoped authority references
   ↓
packages module surface
   ↓
qualified determination context
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible packages module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PackageUnqualified`, `AuthorityAmbiguous`, `RegistrationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxpayerId`, `AuthorityId`, `JurisdictionRef`, `EffectiveInterval`, `TaxPeriod`, `PackageEdition`, `EvidenceRef`, `ApplicabilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock package P1 version 2 lists dependency D version 1 and manifest M2; output retains all three references without marking it approved or effective.

Apply [A](../../TAXATION-ACCEPTANCE-162.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
