<!-- Lifecycle / suspension; planned design only, no implementation claimed. -->

# Ownership

This file owns suspension for Books.

# Does not own

This file does not own institutional membership, legal ownership, commercial entitlements or financial effects. No crypto implementation, protected execution or repository change.

# Invariants

Block new protected mutations without modifying earlier durable transactions or unauthorised metadata. Retain history only for the same authoritative Book/owner; creating a separate legal entity never transfers existing history, rights or finances.

# Integration

~~~text
qualified Book request or snapshot evidence
   ↓
Lifecycle / suspension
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

**Proposed; NotRun.** On isolated Book fixtures verify block new protected mutations without modifying earlier durable transactions or unauthorised metadata. A violating edition or mismatched scoped identity cannot change an existing authoritative owner record. Retain history only for the same authoritative Book/owner; creating a separate legal entity never transfers existing history, rights or finances.

## As built, 2027-01-02

Built in `suspension.rs`. Tested by `suspension_holds_new_changes_only`.
