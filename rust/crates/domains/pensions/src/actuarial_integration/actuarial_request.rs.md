# Ownership

This file owns actuarial request for Pensions.

Exact planned location: [pinned master](../../PENSIONS-DESIGN.md) line 1187; design only, not implementation or execution evidence.

# Does not own

This file does not own Payroll deduction authority, custody, actuarial probability mathematics or general-ledger posting.

# Invariants

Planned module, not implemented at the pin. PENSIONS-DESIGN.md line 1187 specifies src/actuarial_integration/actuarial_request.rs.

Required behavior: Freeze population cut, valuation purpose, basis, and qualified model and assumption versions.

Reconciliation rule: A valuation request descriptor binds supplied exact population cut, purpose and model edition before a result can be attributed; it is not an execution action.

# Integration

```text
scoped scheme, payroll or qualified contribution evidence
   ↓
actuarial request for Pensions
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

File-specific proposed acceptance (NotRun): Requests Q1 and Q2 share label but different cut and edition; preserve distinct requests and no fabricated result.

IPX11 (NotRun): An actuarial valuation receives observed 0% return, while another file has no observed return. Expected: Accept explicit 0 as actual; missing is not zero or expected. Assumption substitution is projected only and identified.


---



### Revision 68: Actuarial Request

**Planned; NotRun.** `src/actuarial_integration/actuarial_request.rs` is absent from pin `2187ba166dcc`; see [PENSIONS-DESIGN.md](../../PENSIONS-DESIGN.md) (pinned blob `5f4adb84c24a38dbf6be545db8445ed11b61952e`, line 1187).

Freeze population cut, valuation purpose, basis, and qualified model and assumption versions.

Acceptance: IPX11 (NotRun): An actuarial valuation receives observed 0% return, while another file has no observed return. Expected: Accept explicit 0 as actual; missing is not zero or expected. Assumption substitution is projected only and identified.
