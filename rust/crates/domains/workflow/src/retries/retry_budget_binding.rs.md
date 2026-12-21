<!-- Retry Budget Binding For Workflow; planned design only, no implementation claimed. -->

# Ownership

This file owns retry budget binding for Workflow. The pinned owner design declares `src/retries/retry_budget_binding.rs` at line 1578.

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Consume configured scoped retry budget and preserve original deadline across rehydration.

# Integration

~~~text
authorised process definition and qualified participant or owner evidence
   ↓
Retry Budget Binding For Workflow
   ↓
authorised process coordinator or independent domain owner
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

**Proposed; NotRun.** New work exceeds configured concurrency or retry budget while independent Books continue. Expected: Apply declared queue/reject/catch-up policy within scope without losing intent or forcing unsafe mode.
