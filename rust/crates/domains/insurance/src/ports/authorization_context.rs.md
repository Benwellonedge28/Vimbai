# Ownership

This file owns the authorization context contract for Insurance `ports`. The planned target `src/ports/authorization_context.rs` appears in the [pinned master](../../INSURANCE-DESIGN.md) at source line 1210.

Exact owning design pin: [rust/crates/domains/insurance/INSURANCE-DESIGN.md:1210](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/insurance/INSURANCE-DESIGN.md#L1210).

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Product terms and party roles are versioned separately; an identity match does not prove policyholder or beneficiary authority. For authorization context, pin the ports record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

**File-specific invariant:** Authorization context descriptor preserves opaque supplied context record and applicable effective interval, separate from policyholder status or decision; no credential handling, decision or data disclosure.

# Integration

```text
approved product catalogue and scoped party references
   ↓
authorization context
   ↓
policy admission
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible authorization context work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownProductEdition`, `PartyScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `product_edition`, `party_role`, `policy_scope`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [I01](../../INSURANCE-ACCEPTANCE-164.md#i01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two synthetic context descriptors share title but different dates and policy references; reader lists independent pointers and no permission issuance.

Original acceptance trace: `rust/crates/domains/insurance/INSURANCE-ACCEPTANCE-164.md#i01`. This is design qualification only; execution and owner acceptance remain NotRun.
