<!-- Registry / migration; planned design only, no implementation claimed. -->

# Ownership

This file owns migration for Books.

# Does not own

This file does not own institutional membership, legal ownership, commercial entitlements or financial effects. No crypto implementation, protected execution or repository change.

# Invariants

Migrate explicitly approved individual mappings and preserve original tier, identity and source cutoff. Reconcile original stable Book, owner and source edition; equal counts or labels do not repair a broken relationship.

# Integration

~~~text
qualified Book request or snapshot evidence
   ↓
Registry / migration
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

**Proposed; NotRun.** On isolated Book fixtures verify migrate explicitly approved individual mappings and preserve original tier, identity and source cutoff. A violating edition or mismatched scoped identity cannot change an existing authoritative owner record. Reconcile original stable Book, owner and source edition; equal counts or labels do not repair a broken relationship.

## As built, 2027-01-02

Built in `migration.rs`. Tested by `an_approved_mapping_keeps_the_tier_and_a_wrong_or_repeated_one_is_refused`.
