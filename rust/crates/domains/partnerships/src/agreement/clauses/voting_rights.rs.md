<!-- Preserve voting rights by version; planned design only, no implementation claimed. -->

# Ownership

This file owns Scoped voting governance view.

# Does not own

This file does not own Financing actions, cash custody, publication or access grants.

# Invariants

An economic stake cannot infer voting entitlement or Book access.

# Integration

~~~text
Approved voting clause and partner identity
   ↓
Preserve voting rights by version
   ↓
Authorized administrative and evidence views
~~~

# Scalability

Page scoped entities under fixed owner cuts.

# Determinism

Pin original IDs and rule/effective editions.

# Resource safety

No implicit state changes or disclosure from a read.

# Errors

ScopeDenied, EvidenceIncomplete.

# Serialization

Retain exact source refs and admissible status separately.

# Testing

**Proposed; NotRun.** **NotRun.** A partner holds 30 percent economic interest but has no current Book grant. The interest remains reportable by an authorized viewer and the partner receives no access.
