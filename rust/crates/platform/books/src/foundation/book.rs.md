<!-- Foundation / book; planned design only, no implementation claimed. -->

# Ownership

This file owns book for Books.

# Does not own

This file does not own institutional membership, legal ownership, commercial entitlements or financial effects. No crypto implementation, protected execution or repository change.

# Invariants

Persist canonical Book ID, explicit profile provenance, scope and lifecycle result independently of client tier label and local cache state. For shared profile rules test each selected descriptor: Personal, Household, Community, Hustle, Sole Trader and Company; unknown legacy descriptors remain unresolved.

# Integration

~~~text
qualified Book request or snapshot evidence
   ↓
Foundation / book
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

**Proposed; NotRun.** On isolated Book fixtures verify persist canonical Book ID, explicit profile provenance, scope and lifecycle result independently of client tier label and local cache state. A violating edition or mismatched scoped identity cannot change an existing authoritative owner record. For shared profile rules test each selected descriptor: Personal, Household, Community, Hustle, Sole Trader and Company; unknown legacy descriptors remain unresolved.

## As built, 2027-01-02

Built in `book.rs`. Tested by `a_legacy_book_keeps_its_tier_and_stays_unresolved`, `each_launch_profile_is_read_as_itself_with_its_provenance`.
