# Ownership

This file owns canonical request digest for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1518](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1518).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1518 specifies src/idempotency/canonical_request_digest.rs.

Required behavior: Canonicalize versioned material inputs, excluding attempt ID/time; approved effect changes require new verification.

**File-specific invariant:** Request evidence descriptor retains original request identity, canonical representation version and opaque digest reference as metadata; no computation or generation of authorization. This is inert proposed record metadata, not an actual operation, permission decision or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
canonical request digest for Automation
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



### Revision 72: Canonical Request Digest For Automation

**Planned; NotRun.** `src/idempotency/canonical_request_digest.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1518.

Canonicalize versioned material inputs, excluding attempt ID/time; approved effect changes require new verification.

Acceptance: WA72-13 (NotRun): Same trigger event replays and later its scoped key is reused with materially changed input. Expected: Return existing occurrence/receipt for same digest; conflicting input cannot reuse prior approval or produce new effect.

**File-specific proposed acceptance (NotRun):** Q1 version v1 hash label H1 and Q1 v2 label H2 remain separate; equal title not equivalence and no effect.

Original acceptance trace: `WA72-13`. This is design qualification only; execution and owner acceptance remain NotRun.
