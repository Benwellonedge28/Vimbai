<!-- Membership / membership reference; planned design only, no implementation claimed. -->

# Ownership

This file owns membership reference for Books.

# Does not own

This file does not own institutional membership, legal ownership, commercial entitlements or financial effects. No crypto implementation, protected execution or repository change.

# Invariants

Reference current owner scope membership with validity and version; grant significance comes from Tenancy or authorized independent Book relation. Verified historic evidence is not current access or authority; keep restored history read-only until separate authoritative checks.

# Integration

~~~text
qualified Book request or snapshot evidence
   ↓
Membership / membership reference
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

**Proposed; NotRun.** On isolated Book fixtures verify reference current owner scope membership with validity and version; grant significance comes from Tenancy or authorized independent Book relation. A violating edition or mismatched scoped identity cannot change an existing authoritative owner record. Verified historic evidence is not current access or authority; keep restored history read-only until separate authoritative checks.

## As built, 2027-01-02

Built in `membership_reference.rs`. Tested by `an_old_version_or_lapsed_reference_is_not_current`.
