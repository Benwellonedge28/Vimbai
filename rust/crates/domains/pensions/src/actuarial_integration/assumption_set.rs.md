# Ownership

This file owns assumption set for Pensions.

Exact planned location: [pinned master](../../PENSIONS-DESIGN.md) line 1193; design only, not implementation or execution evidence.

# Does not own

This file does not own Payroll deduction authority, custody, actuarial probability mathematics or general-ledger posting.

# Invariants

Planned module, not implemented at the pin. PENSIONS-DESIGN.md line 1193 specifies src/actuarial_integration/assumption_set.rs.

Required behavior: Represent explicit observed zero, missing observed data, and forecast assumptions independently.

Reconciliation rule: A versioned assumption descriptor keeps supplied historical observation, explicit zero and projected assumptions distinct.

# Integration

```text
scoped scheme, payroll or qualified contribution evidence
   ↓
assumption set for Pensions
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

Historical named case `IPX11` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1498.

File-specific proposed acceptance (NotRun): Fixture A1 records explicit observed zero, A2 unknown and A3 supplied projection; roundtrip as separate typed states.

IPX11 (NotRun): An actuarial valuation receives observed 0% return, while another file has no observed return. Expected: Accept explicit 0 as actual; missing is not zero or expected. Assumption substitution is projected only and identified.


---



### Revision 68: Assumption Set

**Planned; NotRun.** `src/actuarial_integration/assumption_set.rs` is absent from pin `2187ba166dcc`; see [PENSIONS-DESIGN.md](../../PENSIONS-DESIGN.md) (pinned blob `5f4adb84c24a38dbf6be545db8445ed11b61952e`, line 1193).

Represent explicit observed zero, missing observed data, and forecast assumptions independently.

Acceptance: IPX11 (NotRun): An actuarial valuation receives observed 0% return, while another file has no observed return. Expected: Accept explicit 0 as actual; missing is not zero or expected. Assumption substitution is projected only and identified.
