# Ownership

This file owns death benefit for Pensions.

Exact owning design pin: [rust/crates/domains/pensions/PENSIONS-DESIGN.md:890](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/pensions/PENSIONS-DESIGN.md#L890).

# Does not own

This file does not own Payroll deduction authority, custody, actuarial probability mathematics or general-ledger posting.

# Invariants

Planned module, not implemented at the pin. PENSIONS-DESIGN.md line 890 specifies src/benefits/survivor/death_benefit.rs.

Required behavior: Check governing rights and verified trigger; disclose minimum necessary data to beneficiary.

**File-specific invariant:** Survivor benefit record retains opaque original plan and verified-trigger reference metadata with independently supplied benefit-review pointer. Reader does not expose sensitive personal details or decide entitlement.

# Integration

```text
scoped scheme, payroll or qualified contribution evidence
   ↓
death benefit for Pensions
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

IPX08 (NotRun): Claim or benefits case contains restricted evidence and is requested from another Book. Expected: Deny undisclosed content and references, with scoped sanitized audit evidence. Authorized segmented export omits unnecessary material.


---



### Revision 68: Death Benefit

**Planned; NotRun.** `src/benefits/survivor/death_benefit.rs` is absent from pin `2187ba166dcc`; see [PENSIONS-DESIGN.md](../../../PENSIONS-DESIGN.md) (pinned blob `5f4adb84c24a38dbf6be545db8445ed11b61952e`, line 890).

Check governing rights and verified trigger; disclose minimum necessary data to beneficiary.

Acceptance: IPX08 (NotRun): Claim or benefits case contains restricted evidence and is requested from another Book. Expected: Deny undisclosed content and references, with scoped sanitized audit evidence. Authorized segmented export omits unnecessary material.

**File-specific proposed acceptance (NotRun):** Two mock benefit descriptors share category; one lacks qualifying event reference and one links supplied review evidence. View shows independent metadata coverage only, without payment or protected personal details.

Original acceptance trace: `IPX08`. This is design qualification only; execution and owner acceptance remain NotRun.
