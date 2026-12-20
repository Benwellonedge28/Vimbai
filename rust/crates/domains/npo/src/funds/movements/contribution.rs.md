<!-- Qualify contribution in npo funds / movements; planned design only, no implementation claimed. -->

# Ownership

This file owns contribution administrative evidence status, stable source links and retained decisions in npo funds / movements.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Create economic candidate only from qualified gift evidence; invoice, pledge and contribution receipt are distinct objects. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped funds / movements source references
   ↓
Qualify contribution in npo funds / movements
   ↓
Authorized npo funds / movements reviewer
~~~

# Scalability

Page by the stable contribution identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior contribution readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-01: Record a scheduled USD 100 pledge with no receipt. Expected: Expected 100; confirmed receipts 0; no paid receipt or journal. FS78-02 (NotRun): Apply distinct confirmed receipts USD 30 and USD 20 to a USD 100 pledge, then replay the first. Expected: Fulfilled 50, outstanding 50; both receipts retained once. At Rev176 N02, verify the exact contribution evidence and independent status. USD100 verified restricted to programme A; USD70 committed leaves USD30 eligible. Concurrent independent USD40 request cannot be fully accepted; programme B sees none available.
