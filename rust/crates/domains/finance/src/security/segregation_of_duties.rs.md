# Ownership

This file owns the segregation of duties contract for Finance `security`. The planned target `src/security/segregation_of_duties.rs` appears in the [pinned master](../../FINANCE-DESIGN.md) at source line 1831.

Exact owning design pin: [rust/crates/domains/finance/FINANCE-DESIGN.md:1831](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/finance/FINANCE-DESIGN.md#L1831).

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

A placeholder, estimate, measured zero and missing result have distinct tags. No result event authorizes an effect or expands disclosure rights. For segregation of duties, bind the security record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

**File-specific invariant:** Role separation record is metadata about supplied review references and plan editions; no role issuance, permission decision or approval.

# Integration

```text
authorized measurements, state change evidence and display rules
   ↓
segregation of duties
   ↓
scoped monitoring and authorized next-step review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible segregation of duties work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationUnqualified`, `DisclosureDenied`, `EditionSuperseded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observed_at`, `meaning_kind`, `basis_edition`, `access_ref`, `original_event_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [F05](../../FINANCE-ACCEPTANCE-166.md#f05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two mock review descriptors refer to same plan title but different edition and review record IDs; separate references remain visible without approving either.

Original acceptance trace: `rust/crates/domains/finance/FINANCE-ACCEPTANCE-166.md#f05`. This is design qualification only; execution and owner acceptance remain NotRun.
