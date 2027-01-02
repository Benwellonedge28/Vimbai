<!-- Registry / activation; planned design only, no implementation claimed. -->

# Ownership

This file owns activation for Books.

# Does not own

This file does not own institutional membership, legal ownership, commercial entitlements or financial effects. No crypto implementation, protected execution or repository change.

# Invariants

Gate each launch profile independently; choose unavailable for clients without a qualified representation. Reconcile original stable Book, owner and source edition; equal counts or labels do not repair a broken relationship.

# Integration

~~~text
qualified Book request or snapshot evidence
   ↓
Registry / activation
   ↓
Authorized internal Book status or evidence consumer; source context: authorised Book, client or restore coordinator
~~~

# Scalability

No semantic limit is imposed on qualified Books, memberships or retained history. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, generation cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, Book/organisation identity, evidence type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

**Proposed; NotRun.** On isolated Book fixtures verify gate each launch profile independently; choose unavailable for clients without a qualified representation. A violating edition or mismatched scoped identity cannot change an existing authoritative owner record. Reconcile original stable Book, owner and source edition; equal counts or labels do not repair a broken relationship.

## As built, 2027-01-02

Built in `activation.rs`. Tested by `each_profile_is_gated_alone_and_an_app_that_cannot_show_it_is_told_so`.
