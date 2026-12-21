# Ownership

This file owns underwriting decision for Insurance.

Exact owning design pin: [rust/crates/domains/insurance/INSURANCE-DESIGN.md:400](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/insurance/INSURANCE-DESIGN.md#L400).

# Does not own

This file does not own custody, general accounting, identity verification, or independent actuarial calculations.

# Invariants

Planned module, not implemented at the pin. INSURANCE-DESIGN.md line 400 specifies src/underwriting/underwriting_decision.rs.

Required behavior: Record decision revision, authority and source evidence. Approval alone is not contract binding or payment.

**File-specific invariant:** The decision record binds original application revision and supplied decision reference separately from verified coverage or payment. Catalogue lookup does not make underwriting decisions or bind policy.

# Integration

```text
scoped policy or claim evidence and verified authority
   ↓
underwriting decision for Insurance
   ↓
authorised adjudication, settlement or reporting consumer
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

IPX07 (NotRun): An insurer acknowledges policy application or sends a quotation but not binding proof. Expected: Show proposed/acknowledged, never covered or paid. Stale quotation acceptance cannot issue a policy.


---



### Revision 68: Underwriting Decision

**Planned; NotRun.** `src/underwriting/underwriting_decision.rs` is absent from pin `2187ba166dcc`; see [INSURANCE-DESIGN.md](../../INSURANCE-DESIGN.md) (pinned blob `d21c500615293ccf9dfa48a72ca464d02faf185c`, line 400).

Record decision revision, authority and source evidence. Approval alone is not contract binding or payment.

Acceptance: IPX07 (NotRun): An insurer acknowledges policy application or sends a quotation but not binding proof. Expected: Show proposed/acknowledged, never covered or paid. Stale quotation acceptance cannot issue a policy.

**File-specific proposed acceptance (NotRun):** Two hypothetical application records share quote amount but different edition IDs, only one has a supplied decision pointer. Reader shows supplied evidence statuses and no binding, coverage or payment outcome.

Original acceptance trace: `IPX07`. This is design qualification only; execution and owner acceptance remain NotRun.
