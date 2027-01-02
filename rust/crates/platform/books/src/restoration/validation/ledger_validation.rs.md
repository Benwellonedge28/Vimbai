<!-- Books ledger validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns ledger validation for Books.

# Does not own

This file does not own institutional membership, legal ownership, commercial entitlements or financial effects; no operational execution, authorization or funds movement.

# Invariants

Verify certified ledger owner evidence within Book scope without re-posting restored records.

# Integration

~~~text
qualified Book request or snapshot evidence
   ↓
Books ledger validation contract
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

**Proposed; NotRun.** BK73-14 (NotRun): Two Book archives have equal record totals but swap profile revision, legal owner link or record IDs. Expected: Block qualified activation despite valid checksums. Preserve original Book and isolated evidence. Assert the ledger validation evidence has the exact owner revision and cut; unrelated owner state remains unchanged.

## As built, 2027-01-02

Built in `ledger_validation.rs`. Tested by `an_uncertified_ledger_is_not_valid`.
