<!-- Qualify entitlement reconstruction in pensions entitlements; planned design only, no implementation claimed. -->

# Ownership

This file owns entitlement reconstruction administrative evidence status, stable source links and retained decisions in pensions entitlements.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Replay eligible source facts and immutable version chain, reject missing member correspondence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped entitlements source references
   ↓
Qualify entitlement reconstruction in pensions entitlements
   ↓
Authorized pensions entitlements reviewer
~~~

# Scalability

Page by the stable entitlement reconstruction identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior entitlement reconstruction readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file IPX15: A migration carries equal counts but assigns one contribution or claim receipt to another member or Book. Expected: Block activation, preserve correct active history; exact relationships, scope and receipt identities must match. At Rev176 P06, verify the exact entitlement reconstruction evidence and independent status. USD60 approved and USD40 observed leaves USD20 open; posting a journal cannot mark the remainder settled.
