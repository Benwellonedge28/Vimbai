<!-- Offline Reconciliation For Automation; planned design only, no implementation claimed. -->

# Ownership

This file owns offline reconciliation for Automation. The pinned owner design declares `src/offline/offline_reconciliation.rs` at line 2427.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Require current scoped authority and original action evidence on reconnect; prevent duplicate original operation.

# Integration

~~~text
authorised business trigger and scoped action evidence
   ↓
Offline Reconciliation For Automation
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

**Proposed; NotRun.** An offline participant completes a draft under authority later revoked while disconnected. Expected: Preserve local work yet block protected dispatch until current authority and version are qualified.
