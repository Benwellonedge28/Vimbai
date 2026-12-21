<!-- Missing Receipt For Workflow; planned design only, no implementation claimed. -->

# Ownership

This file owns missing receipt for Workflow. The pinned owner design declares `src/recovery/reconciliation/missing_receipt.rs` at line 2282.

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Seek original owner receipt/canonical evidence. A missing cached receipt neither proves absence nor definitive failure.

# Integration

~~~text
authorised process definition and qualified participant or owner evidence
   ↓
Missing Receipt For Workflow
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

**Proposed; NotRun.** A worker loses the reply after a qualified owner committed one action. Expected: Original operation lookup returns one receipt and one completion. Unavailable lookup remains unknown; never redrive under a fresh operation ID.
