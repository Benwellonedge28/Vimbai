<!-- Execution Status For Automation; planned design only, no implementation claimed. -->

# Ownership

This file owns execution status for Automation. The pinned owner design declares `src/execution/execution_status.rs` at line 1246.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Separate queued, running, pending receipt, completed and outcome unknown; state label is derived from evidence.

# Integration

~~~text
authorised business trigger and scoped action evidence
   ↓
Execution Status For Automation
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

**Proposed; NotRun.** An action returns HTTP 200 receipt of request but domain outcome is unconfirmed. Expected: Record Delivered/Pending, not applied or complete; obtain qualified receipt from owner before progressing.
