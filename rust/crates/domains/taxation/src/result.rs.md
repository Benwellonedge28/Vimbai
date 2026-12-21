# Ownership

This file owns the result contract for Taxation `src`. The planned target `src/result.rs` appears in the [pinned master](../TAXATION-DESIGN.md) at source line 3512.

Exact owning design pin: [rust/crates/domains/taxation/TAXATION-DESIGN.md:3512](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L3512).

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Keep taxpayer identity, registration status, statutory context, approved rule edition and filing mandate separate. Preserve effective and publication dates with qualified source. Repository fixtures are not current tax rules. Missing or conflicting authority evidence cannot select a default jurisdiction or rate. Attach result to the exact src record, retain source edition and distinguish observation, approval and independent evidence.

**File-specific invariant:** File-specific design boundary preserves typed tax-result descriptor retains source-rule edition, reported basis and missing/invalid/provisional evidence grade separately from statutory or filing result. Keep independent original record scope, evidence reference and documentary coverage; a read fixture cannot establish external authority or financial effect.

# Integration

```text
approved versioned rule sources and scoped authority references
   ↓
result
   ↓
qualified determination context
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible result work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PackageUnqualified`, `AuthorityAmbiguous`, `RegistrationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxpayerId`, `AuthorityId`, `JurisdictionRef`, `EffectiveInterval`, `TaxPeriod`, `PackageEdition`, `EvidenceRef`, `ApplicabilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A](../TAXATION-ACCEPTANCE-162.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two synthetic calculations have equal displayed amount but differing source rule editions, one missing original basis. Reader retains incomplete status without filing or advice.

Original acceptance trace: `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#a`. This is design qualification only; execution and owner acceptance remain NotRun.
