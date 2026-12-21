<!-- Schedule Registry; planned design only, no implementation claimed. -->

# Ownership

This file owns schedule registry for Automation. The pinned owner design declares `src/scheduling/schedule_registry.rs` at line 842.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Use scoped stable identifiers and record active revisions atomically so concurrent schedules do not create duplicate logical occurrences.

# Integration

~~~text
authorised business trigger and scoped action evidence
   ↓
Schedule Registry
   ↓
authorised runtime and domain-effect consumer
~~~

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

**Proposed; NotRun.** Same trigger event replays and later its scoped key is reused with materially changed input. Expected: Return existing occurrence/receipt for same digest; conflicting input cannot reuse prior approval or produce new effect.
