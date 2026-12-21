# Ownership

This file owns the reliefs module surface contract for Taxation `reliefs`. The planned target `src/reliefs/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 1645.

Exact repository placement verified against pinned master line 1645; planned design only, not implementation evidence.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Do not suggest avoidance, change legal classifications or infer personal eligibility from labels. Record explicitly qualified inputs and separate tax type, period, source, extension and uncertainty. Relief/credit cannot be assumed when evidence is missing. Expose mapped local interfaces: `exemptions/`, `incentives/`, `lifecycle/`, `relief_definition.rs`, `relief_eligibility.rs`, `relief_evidence.rs`, `relief_registry.rs`. Importing them does not activate policy or perform an external action.

Reconciliation rule: Relief catalogue identity, effective interval, externally supplied qualification and evidence status remain separate; module import establishes no legal entitlement. Exact direct descriptors: exemptions/, incentives/, lifecycle/, relief_definition.rs, relief_eligibility.rs, relief_evidence.rs, relief_registry.rs.

# Integration

```text
qualified source facts and applicable approved policy edition
   ↓
reliefs module surface
   ↓
typed regime results and independent recognition
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible reliefs module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EligibilityUnverified`, `PolicyUnavailable`, `TaxBasisMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxType`, `JurisdictionRef`, `FactRevision`, `PolicyEdition`, `TaxBase`, `ExactTax`, `Currency`, `Qualification`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic relief descriptions share a label but have distinct versions; only one has a reviewed source and neither proves eligibility for the other.

Apply [C](../../TAXATION-ACCEPTANCE-162.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
