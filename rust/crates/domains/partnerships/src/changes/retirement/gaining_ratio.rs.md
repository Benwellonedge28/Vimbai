# Ownership

This file owns the gaining ratio contract for Partnerships `changes/retirement`. The planned target `src/changes/retirement/gaining_ratio.rs` appears in the [pinned master](../../../PARTNERSHIPS-DESIGN.md) at source line 958.

Exact owning design pin: [rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md:958](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md#L958).

# Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

# Invariants

Receipt or valuation does not confer title; apply only the approved scope at valid time. Prior edition and pending disputes stay visible. For gaining ratio, pin the applicable basis, exact inputs, denominator and cutoff; reconcile constituent amounts and preserve residual or unresolved basis rather than silently dropping it.

**File-specific invariant:** File-specific design boundary preserves exact supplied ratio basis and original effective-date/edition evidence distinct from source contributions and actual ownership. Keep independent original record scope, evidence reference and documentary coverage; a read fixture cannot establish external authority or financial effect.

# Integration

```text
approved partner event and valuation references
   ↓
gaining ratio
   ↓
partner registry, Accounting and successor review
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible gaining ratio work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InterestRevisionConflict`, `ValuationUnqualified`, `SuccessionAuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `change_id`, `interest_revision`, `effective_interval`, `valuation_ref`, `affected_partner_set`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [P04](../../../PARTNERSHIPS-ACCEPTANCE-165.md#p04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two fictional proposed ratio records share nominal values but differ basis revision IDs, one missing effective-date metadata. Reader retains independent evidence status, no ownership change.

Original acceptance trace: `rust/crates/domains/partnerships/PARTNERSHIPS-ACCEPTANCE-165.md#p04`. This is design qualification only; execution and owner acceptance remain NotRun.
