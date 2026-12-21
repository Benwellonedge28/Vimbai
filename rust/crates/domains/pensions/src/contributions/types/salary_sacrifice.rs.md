# Ownership

This file owns salary sacrifice for Pensions.

Exact owning design pin: [rust/crates/domains/pensions/PENSIONS-DESIGN.md:649](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/pensions/PENSIONS-DESIGN.md#L649).

# Does not own

This file does not own Payroll deduction authority, custody, actuarial probability mathematics or general-ledger posting.

# Invariants

Planned module, not implemented at the pin. PENSIONS-DESIGN.md line 649 specifies src/contributions/types/salary_sacrifice.rs.

Required behavior: Require valid current plan and payroll treatment evidence; avoid silently recategorizing ordinary withholding.

**File-specific invariant:** Contribution record retains payroll category, original plan edition and remittance-observation references as distinct metadata, not an eligibility decision or actual payroll operation.

# Integration

```text
scoped scheme, payroll or qualified contribution evidence
   ↓
salary sacrifice for Pensions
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

IPX09 (NotRun): Payroll deducts USD100; fund verifies only USD80 remitted. Expected: Preserve USD100 deducted, USD80 received, USD20 unmatched. Member allocation cannot total USD100 absent other verified funds.


---



### Revision 68: Salary Sacrifice

**Planned; NotRun.** `src/contributions/types/salary_sacrifice.rs` is absent from pin `2187ba166dcc`; see [PENSIONS-DESIGN.md](../../../PENSIONS-DESIGN.md) (pinned blob `5f4adb84c24a38dbf6be545db8445ed11b61952e`, line 649).

Require valid current plan and payroll treatment evidence; avoid silently recategorizing ordinary withholding.

Acceptance: IPX09 (NotRun): Payroll deducts USD100; fund verifies only USD80 remitted. Expected: Preserve USD100 deducted, USD80 received, USD20 unmatched. Member allocation cannot total USD100 absent other verified funds.

**File-specific proposed acceptance (NotRun):** Mock payroll classification C1 with plan edition P1 and contribution observation belonging to P2 remain distinct; view leaves remittance-link qualification unresolved and no funds moved.

Original acceptance trace: `IPX09`. This is design qualification only; execution and owner acceptance remain NotRun.
