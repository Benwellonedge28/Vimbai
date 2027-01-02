<!-- Foundation / book type; planned design only, no implementation claimed. -->

# Ownership

This file owns book type for Books.

# Does not own

This file does not own institutional membership, legal ownership, commercial entitlements or financial effects. No crypto implementation, protected execution or repository change.

# Invariants

Represent descriptor identity/revision separately from preserved legacy tier; unknown or omitted classification never asserts Personal. For shared profile rules test each selected descriptor: Personal, Household, Community, Hustle, Sole Trader and Company; unknown legacy descriptors remain unresolved.

# Integration

~~~text
qualified Book request or snapshot evidence
   ↓
Foundation / book type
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

**Proposed; NotRun.** On isolated Book fixtures verify represent descriptor identity/revision separately from preserved legacy tier; unknown or omitted classification never asserts Personal. A violating edition or mismatched scoped identity cannot change an existing authoritative owner record. For shared profile rules test each selected descriptor: Personal, Household, Community, Hustle, Sole Trader and Company; unknown legacy descriptors remain unresolved.

## As built, 2027-01-02

Built in `book_type.rs`. Tested by `six_profiles_have_distinct_ids_and_an_unresolved_book_is_not_personal`.
