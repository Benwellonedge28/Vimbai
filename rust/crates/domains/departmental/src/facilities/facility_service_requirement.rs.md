<!-- Qualify facility service requirement in departmental facilities; planned design only, no implementation claimed. -->

# Ownership

This file owns facility service requirement administrative evidence status, stable source links and retained decisions in departmental facilities.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Record needed property service and owner without claiming service delivery. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped facilities source references
   ↓
Qualify facility service requirement in departmental facilities
   ↓
Authorized departmental facilities reviewer
~~~

# Scalability

Page by the stable facility service requirement identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior facility service requirement readback state unchanged. Never infer a pass.

# Serialization

Versioned boundary fields: `space_ref`, `occupancy_interval`, `dimension`, `reading_ref`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** At Rev176 D135-B, verify the exact facility service requirement evidence and independent status. **Resource conservation and destination receipts (NotRun).** A department requests ten stock units. Inventory confirms seven dispatched and six accepted by destination; visible states are seven dispatched, six accepted, one unresolved in transit, three not dispatched. A simultaneous attempt to exclusively reassign the in-transit resources must not commit. Asset and Facilities assignments never create ledger, disposal or maintenance clearance. On timeout, reconcile using the original request before retry.
