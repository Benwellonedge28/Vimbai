# Ownership

This file owns preserved rights for Pensions.

Exact planned location: [pinned master](../../PENSIONS-DESIGN.md) line 1007; design only, not implementation or execution evidence.

# Does not own

This file does not own Payroll deduction authority, custody, actuarial probability mathematics or general-ledger posting.

# Invariants

Planned module, not implemented at the pin. PENSIONS-DESIGN.md line 1007 specifies src/portability/preserved_rights.rs.

Required behavior: Verify rights retained from source including service, vesting and exceptions under qualified governing rule.

Reconciliation rule: A preserved-rights descriptor records original source scheme, transferred observation and unresolved destination evidence independently; it makes no legal entitlement determination.

# Integration

```text
scoped scheme, payroll or qualified contribution evidence
   ↓
preserved rights for Pensions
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

Historical named case `IPX13` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1500.

File-specific proposed acceptance (NotRun): Synthetic source S1 provides rights metadata R1 and destination record absent; retain unresolved correspondence and original history.

IPX13 (NotRun): Transfer approved for USD500; one side reports dispatch while receiving scheme has not confirmed. Expected: Keep transfer unconfirmed, preserve rights under governing policy, resolve by original operation and both statements before finalizing.


---



### Revision 68: Preserved Rights

**Planned; NotRun.** `src/portability/preserved_rights.rs` is absent from pin `2187ba166dcc`; see [PENSIONS-DESIGN.md](../../PENSIONS-DESIGN.md) (pinned blob `5f4adb84c24a38dbf6be545db8445ed11b61952e`, line 1007).

Verify rights retained from source including service, vesting and exceptions under qualified governing rule.

Acceptance: IPX13 (NotRun): Transfer approved for USD500; one side reports dispatch while receiving scheme has not confirmed. Expected: Keep transfer unconfirmed, preserve rights under governing policy, resolve by original operation and both statements before finalizing.
