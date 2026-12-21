# Ownership

This file owns the actuarial provider contract for Insurance `ports`. The planned target `src/ports/actuarial_provider.rs` appears in the [pinned master](../../INSURANCE-DESIGN.md) at source line 1192.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Product terms and party roles are versioned separately; an identity match does not prove policyholder or beneficiary authority. For actuarial provider, pin the ports record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

A provider response reference must match the request identity and input edition without evaluating the provider model locally.

# Integration

```text
approved product catalogue and scoped party references
   ↓
actuarial provider
   ↓
policy admission
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible actuarial provider work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownProductEdition`, `PartyScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `product_edition`, `party_role`, `policy_scope`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic requests R1 and R2 cite different input editions; a response for R2 cannot close R1 even if its amount matches.

Apply [I01](../../INSURANCE-ACCEPTANCE-164.md#i01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
