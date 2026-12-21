# Ownership

This file owns the certificate interface contract for Taxation `authorities/interfaces`. The planned target `src/authorities/interfaces/certificate_interface.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 2579.

Exact planned placement: [pinned master](../../../TAXATION-DESIGN.md) at source line 2579; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Keep taxpayer identity, registration status, statutory context, approved rule edition and filing mandate separate. Preserve effective and publication dates with qualified source. Repository fixtures are not current tax rules. Missing or conflicting authority evidence cannot select a default jurisdiction or rate. Attach certificate interface to the exact authorities / interfaces record, retain source edition and distinguish observation, approval and independent evidence.

Reconciliation rule: The interface records supplied certificate document identity, original edition and an independently supplied review descriptor; its existence alone does not establish official acceptance.

# Integration

```text
approved versioned rule sources and scoped authority references
   ↓
certificate interface
   ↓
qualified determination context
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible certificate interface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PackageUnqualified`, `AuthorityAmbiguous`, `RegistrationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxpayerId`, `AuthorityId`, `JurisdictionRef`, `EffectiveInterval`, `TaxPeriod`, `PackageEdition`, `EvidenceRef`, `ApplicabilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fictional tax document certificate C1 edition 2 has no review record; read C1 edition 2, review absent and no legal status inferred.

Apply [A](../../../TAXATION-ACCEPTANCE-162.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
