# Ownership

This file owns the peril category contract for Insurance `taxonomy`. The planned target `src/taxonomy/peril_category.rs` appears in the [pinned master](../../INSURANCE-DESIGN.md) at source line 269.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Product terms and party roles are versioned separately; an identity match does not prove policyholder or beneficiary authority. For peril category, pin the taxonomy record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

A category derives from the supplied catalogue edition and does not itself prove event occurrence, coverage, or claim entitlement.

# Integration

```text
approved product catalogue and scoped party references
   ↓
peril category
   ↓
policy admission
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible peril category work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownProductEdition`, `PartyScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `product_edition`, `party_role`, `policy_scope`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture category C1 and C2 share a label but different catalogue identities; output preserves both and no claim state changes.

Apply [I01](../../INSURANCE-ACCEPTANCE-164.md#i01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
