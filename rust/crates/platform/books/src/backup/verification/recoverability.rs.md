<!-- Books recoverability contract; planned design only, no implementation claimed. -->

# Ownership

This file owns recoverability for Books.

# Does not own

This file does not own institutional membership, legal ownership, commercial entitlements or financial effects; no operational execution, authorization or funds movement.

# Invariants

Report checked backup bytes and isolated restore separately from activation eligibility.

# Integration

~~~text
qualified Book request or snapshot evidence
   ↓
Books recoverability contract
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

**Proposed; NotRun.** BK73-09 (NotRun): Open an archived Book with eligible read access but a revoked former member or writer is named in the package. Expected: History may stage read-only; current authoritative membership and writer fence are never inherited. Assert the recoverability evidence has the exact owner revision and cut; unrelated owner state remains unchanged.

## As built, 2027-01-02

Built in `recoverability.rs`. Tested by `checked_bytes_alone_are_not_recoverable`.
