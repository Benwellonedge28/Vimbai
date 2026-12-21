# Ownership

This file owns obligation result for Pensions.

Exact planned location: [pinned master](../../../PENSIONS-DESIGN.md) line 1230; design only, not implementation or execution evidence.

# Does not own

This file does not own Payroll deduction authority, custody, actuarial probability mathematics or general-ledger posting.

# Invariants

Planned module, not implemented at the pin. PENSIONS-DESIGN.md line 1230 specifies src/actuarial_integration/results/obligation_result.rs.

Required behavior: Identify model, purpose, uncertainty and inputs; actuarial value does not itself recognize an accounting obligation.

Reconciliation rule: The supplied actuarial obligation descriptor retains model edition and basis distinct from recognized accounting obligation.

# Integration

```text
scoped scheme, payroll or qualified contribution evidence
   ↓
obligation result for Pensions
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

Historical named case `IPX12` (NotRun), verified [catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1499.

File-specific proposed acceptance (NotRun): Fixture O1 contains supplied modeled value 100 but no accounting recognition evidence; expose modeled result alone.

IPX12 (NotRun): Defined-benefit member has earned a contractual pension while no individual units are owned. Expected: Expose earned entitlement, payable state and actuarial liability separately; do not present balance as individually withdrawable cash.


---



### Revision 68: Obligation Result

**Planned; NotRun.** `src/actuarial_integration/results/obligation_result.rs` is absent from pin `2187ba166dcc`; see [PENSIONS-DESIGN.md](../../../PENSIONS-DESIGN.md) (pinned blob `5f4adb84c24a38dbf6be545db8445ed11b61952e`, line 1230).

Identify model, purpose, uncertainty and inputs; actuarial value does not itself recognize an accounting obligation.

Acceptance: IPX12 (NotRun): Defined-benefit member has earned a contractual pension while no individual units are owned. Expected: Expose earned entitlement, payable state and actuarial liability separately; do not present balance as individually withdrawable cash.
