# Ownership

This file owns dispatch identity guard for Workflow.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:2088](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L2088).

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 2088 specifies src/concurrency/dispatch_identity_guard.rs.

Required behavior: Prevent same key from dispatching changed parameters under reused approval or fence.

**File-specific invariant:** Dispatch-review metadata preserves original operation and attempt identifiers with historical classification rather than initiating work. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
dispatch identity guard for Workflow
   ↓
authorised process coordinator or independent domain owner
```

# Scalability

No semantic limit is imposed on qualified workflow instances, occurrences or retained receipts. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, workflow cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, definition and step identity, receipt type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

WA72-13 (NotRun): Same trigger event replays and later its scoped key is reused with materially changed input. Expected: Return existing occurrence/receipt for same digest; conflicting input cannot reuse prior approval or produce new effect.


---



### Revision 72: Dispatch Identity Guard For Workflow

**Planned; NotRun.** `src/concurrency/dispatch_identity_guard.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 2088.

Prevent same key from dispatching changed parameters under reused approval or fence.

Acceptance: WA72-13 (NotRun): Same trigger event replays and later its scoped key is reused with materially changed input. Expected: Return existing occurrence/receipt for same digest; conflicting input cannot reuse prior approval or produce new effect.

**File-specific proposed acceptance (NotRun):** Two observations share O1 but have distinct attempts A1,A2; retain O1 and both attempts, no replacement dispatch.

Original acceptance trace: `WA72-13`. This is design qualification only; execution and owner acceptance remain NotRun.
