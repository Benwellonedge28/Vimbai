<!-- Alert resolution requires matching corrective owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns binding qualified corrective outcome to one alert occurrence.

# Does not own

This file does not own applying correction or treating acknowledgment as proof.

# Invariants

Acknowledge remains separate from resolved. Require corrective owner receipt bound to original operation and rule scope; a different condition or scope cannot close this alert.

# Integration

~~~text
Scoped corrective receipt
   ↓
Alert resolution requires matching corrective owner evidence
   ↓
Alert resolution review
~~~

# Scalability

Page relevant evidence without raw protected payload loading.

# Determinism

Pin occurrence and exact condition revision.

# Resource safety

Read authorized disposition only and never execute corrective work.

# Errors

WrongOwner, UnrelatedOperation, EvidencePending.

# Serialization

Occurrence, rule and exact owner receipt refs.

# Testing

**Proposed; NotRun.** Acknowledged import alert stays open until matching repair receipt; unrelated receipt changes nothing.
