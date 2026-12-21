# Ownership

This file owns salary based for Pensions.

Exact owning design pin: [rust/crates/domains/pensions/PENSIONS-DESIGN.md:840](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/pensions/PENSIONS-DESIGN.md#L840).

# Does not own

This file does not own Payroll deduction authority, custody, actuarial probability mathematics or general-ledger posting.

# Invariants

Planned module, not implemented at the pin. PENSIONS-DESIGN.md line 840 specifies src/entitlements/calculation/salary_based.rs.

Required behavior: Use qualified pensionable earnings and period basis, not gross payroll approximation.

**File-specific invariant:** Salary-based entitlement projection record preserves source earnings-period reference and supplied basis/result metadata, without computing actual entitlement or substituting gross-pay observation for independently sourced pensionable earnings.

# Integration

```text
scoped scheme, payroll or qualified contribution evidence
   ↓
salary based for Pensions
   ↓
authorised member, fund reconciliation or independent accounting consumer
```

# Scalability

No semantic limit is imposed on claim or member counts, retained revisions or operation volume. Page by stable seek position and enforce configurable budgets with explicit resumable failure.

# Determinism

Use pinned scope, effective and recorded cuts, evidence revision and stable ordering. Replays cannot depend on arrival time or wall clock without an explicit captured policy input.

# Resource safety

Use Safe Rust only. Stream bounded pages, use checked sizes and release handles on cancellation; committed data and original evidence survive aborted attempts.

# Errors

Distinguish unsupported, invalid scope, conflict, budget exhaustion, unavailable and unknown commitment. Do not infer success from absent evidence or disclose records through errors.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

IPX12 (NotRun): Defined-benefit member has earned a contractual pension while no individual units are owned. Expected: Expose earned entitlement, payable state and actuarial liability separately; do not present balance as individually withdrawable cash.


---



### Revision 68: Salary Based

**Planned; NotRun.** `src/entitlements/calculation/salary_based.rs` is absent from pin `2187ba166dcc`; see [PENSIONS-DESIGN.md](../../../PENSIONS-DESIGN.md) (pinned blob `5f4adb84c24a38dbf6be545db8445ed11b61952e`, line 840).

Use qualified pensionable earnings and period basis, not gross payroll approximation.

Acceptance: IPX12 (NotRun): Defined-benefit member has earned a contractual pension while no individual units are owned. Expected: Expose earned entitlement, payable state and actuarial liability separately; do not present balance as individually withdrawable cash.

**File-specific proposed acceptance (NotRun):** Two fictional projection results have equal values but one cites gross payroll descriptor and another supplied pensionable-earnings basis. Reader distinguishes source basis and leaves first unresolved without award or payment.

Original acceptance trace: `IPX12`. This is design qualification only; execution and owner acceptance remain NotRun.
