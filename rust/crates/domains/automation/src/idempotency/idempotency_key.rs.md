# Ownership

This file owns idempotency key for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1514](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1514).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1514 specifies src/idempotency/idempotency_key.rs.

Required behavior: Derive with tenant, Book, occurrence, step and approved action identity/version; digest bound separately.

**File-specific invariant:** Idempotency record references original logical operation and scope separately from recorded outcome. This is inert proposed record metadata, not an actual operation, permission decision or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
idempotency key for Automation
   ↓
authorised runtime and domain-effect consumer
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



### Revision 72: Idempotency Key For Automation

**Planned; NotRun.** `src/idempotency/idempotency_key.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1514.

Derive with tenant, Book, occurrence, step and approved action identity/version; digest bound separately.

Acceptance: WA72-13 (NotRun): Same trigger event replays and later its scoped key is reused with materially changed input. Expected: Return existing occurrence/receipt for same digest; conflicting input cannot reuse prior approval or produce new effect.

**File-specific proposed acceptance (NotRun):** Synthetic K1 in scope B1 references O1, K1 in B2 references O2; preserve scoped identity records and no operations.

Original acceptance trace: `WA72-13`. This is design qualification only; execution and owner acceptance remain NotRun.
