<!-- Contracts / transaction; planned design only, no implementation claimed. -->

# Ownership

This file owns transaction for Books.

# Does not own

This file does not own institutional membership, legal ownership, commercial entitlements or financial effects. No protected action is initiated here.

# Invariants

Atomically persist Book and required owner association where shared authority supports it; otherwise persist staged progress explicitly before active. Return internal administrative evidence only. Archived authority never activates a writer, sync, or posting. For profile-sensitive branches test Personal, Household, Community, Hustle, Sole Trader and Company without silently relabeling ambiguous legacy profiles.

# Integration

~~~text
qualified Book request or snapshot evidence
   ↓
Contracts / transaction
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

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: Atomically persist Book and required owner association where shared authority supports it; otherwise persist staged progress explicitly before active. Replay in the same scope using one incompatible source edition and verify the original qualified result is retained. For profile-sensitive branches test Personal, Household, Community, Hustle, Sole Trader and Company without silently relabeling ambiguous legacy profiles.

## As built, 2027-01-02

Built in `transaction.rs`. Tested by `a_book_without_its_owner_is_not_active`.
