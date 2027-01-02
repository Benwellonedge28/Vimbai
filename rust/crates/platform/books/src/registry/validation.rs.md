<!-- Books validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns validation for Books.

# Does not own

This file does not own institutional membership, legal ownership, commercial entitlements or financial effects; no operational execution, authorization or funds movement.

# Invariants

Reject missing/unknown descriptor or ambiguous collision for protected create. Preserve unsupported-but-recognizable records for inspection.

# Integration

~~~text
qualified Book request or snapshot evidence
   ↓
Books validation contract
   ↓
authorised Book, client or restore coordinator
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

**Proposed; NotRun.** BK73-07 (NotRun): Run all five legacy tiers on old client and receive missing, null, unknown and conflicting classification on the new path. Expected: Legacy ABI preserves exact supported values. New reader rejects or presents unresolved rather than silently defaulting any ambiguity to Personal. Assert the validation evidence has the exact owner revision and cut; unrelated owner state remains unchanged.

## As built, 2027-01-02

Built in `validation.rs`. Tested by `a_create_needs_one_known_type_and_an_unsupported_record_is_still_readable`.
