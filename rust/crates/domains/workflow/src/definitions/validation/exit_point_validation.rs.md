<!-- Exit Point Validation For Workflow; planned design only, no implementation claimed. -->

# Ownership

This file owns exit point validation for Workflow. The pinned owner design declares `src/definitions/validation/exit_point_validation.rs` at line 479.

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Check exit requires every necessary branch outcome, including explicit failures and bypass policy.

# Integration

~~~text
authorised process definition and qualified participant or owner evidence
   ↓
Exit Point Validation For Workflow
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

**Proposed; NotRun.** Two required parallel branches finish together, including a duplicate receipt. Expected: Both distinct branch obligations count once, the join activates once, and unmatched/late receipts remain attributable.
