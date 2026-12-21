# Ownership

This file owns the rates / resolution module surface contract for Taxation `rates/resolution`. The planned target `src/rates/resolution/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 713.

Exact owning design pin: [rust/crates/domains/taxation/TAXATION-DESIGN.md:713](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L713).

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Evaluate approved, versioned rule exercise only, using exact typed bases and declared rounding. Zero rate, exemption, missing rate and out-of-scope are distinct. No arbitrary expression execution or current-rate fallback. A calculation returns a candidate, not filing or payment. Expose mapped local interfaces: `applicable_rate.rs`, `effective_rate.rs`, `overlapping_rate.rs`, `preferential_rate.rs`, `rate_precedence.rs`, `treaty_rate.rs`, `unresolved_rate.rs`. Importing them does not activate policy or perform an external action.

**File-specific invariant:** Inert owner-local facade preserves declared source-precedence metadata and supplied observations/coverage, not current statutory interpretation. Import changes no financial or authority state. Exact direct Rust planned child contracts: effective_rate.rs, applicable_rate.rs, preferential_rate.rs, treaty_rate.rs, rate_precedence.rs, overlapping_rate.rs, unresolved_rate.rs. Direct owner-local child contracts: `applicable_rate.rs.md`, `effective_rate.rs.md`, `overlapping_rate.rs.md`, `preferential_rate.rs.md`, `rate_precedence.rs.md`, `treaty_rate.rs.md`, `unresolved_rate.rs.md`.

# Integration

```text
qualified monetary and nonmonetary taxable facts and approved rule package
   ↓
rates / resolution module surface
   ↓
exact tax determination and review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible rates / resolution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RateUnavailable`, `BasisInvalid`, `AmbiguousRule`, `UnsupportedPrecision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FactId`, `TaxBase`, `Unit`, `Currency`, `RateEdition`, `PolicyEdition`, `ExactTax`, `Residual`, `RuleEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [B](../../../TAXATION-ACCEPTANCE-162.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two toy rate-source records overlap effective window and no supplied precedence reference. Reader marks ambiguity without choosing a rate.

Original acceptance trace: `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#b`. This is design qualification only; execution and owner acceptance remain NotRun.
