<!-- Qualify returned settlement in pensions settlements; planned design only, no implementation claimed. -->

# Ownership

This file owns returned settlement administrative evidence status, stable source links and retained decisions in pensions settlements.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Append return against earlier confirmed receipt and retain both records; recalculate outstanding after owner reconciliation. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped settlements source references
   ↓
Qualify returned settlement in pensions settlements
   ↓
Authorized pensions settlements reviewer
~~~

# Scalability

Page by the stable returned settlement identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior returned settlement readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file IPX14: Benefit award exists, payment instruction sent, then payment is returned. Expected: Receipt is not final settlement; reopen outstanding balance via distinct returned evidence, and never resend on a new operation blindly. At Rev176 P06, verify the exact returned settlement evidence and independent status. USD60 approved and USD40 observed leaves USD20 open; posting a journal cannot mark the remainder settled.
