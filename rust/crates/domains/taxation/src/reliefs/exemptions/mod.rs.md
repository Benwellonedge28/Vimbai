# Ownership

This file owns the reliefs / exemptions module surface contract for Taxation `reliefs/exemptions`. The planned target `src/reliefs/exemptions/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 1652.

Exact repository placement verified against pinned master line 1652; planned design only, not implementation evidence.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Do not suggest avoidance, change legal classifications or infer personal eligibility from labels. Record explicitly qualified inputs and separate tax type, period, source, extension and uncertainty. Relief/credit cannot be assumed when evidence is missing. Expose mapped local interfaces: `institutional_exemption.rs`, `product_exemption.rs`, `sector_exemption.rs`, `taxpayer_exemption.rs`, `transaction_exemption.rs`. Importing them does not activate policy or perform an external action.

Reconciliation rule: Record separately reviewed exemption categories and source scope; no determination is made. Direct owner-local children: taxpayer_exemption.rs, transaction_exemption.rs, product_exemption.rs, sector_exemption.rs, institutional_exemption.rs.

# Integration

```text
qualified source facts and applicable approved policy edition
   ↓
reliefs / exemptions module surface
   ↓
typed regime results and independent recognition
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible reliefs / exemptions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EligibilityUnverified`, `PolicyUnavailable`, `TaxBasisMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxType`, `JurisdictionRef`, `FactRevision`, `PolicyEdition`, `TaxBase`, `ExactTax`, `Currency`, `Qualification`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Product and taxpayer references in a synthetic fixture share the same label but incompatible record kinds; never substitute one for the other.

Apply [C](../../../TAXATION-ACCEPTANCE-162.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
