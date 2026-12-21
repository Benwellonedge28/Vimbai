<!-- Qualify drawing approval binding in partnerships drawings; planned design only, no implementation claimed. -->

# Ownership

This file owns drawing approval binding administrative evidence status, stable source links and retained decisions in partnerships drawings.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Booked capital, a promise, a drawing and a repayable loan must have distinct kinds and reconciliation paths; retirement does not collapse their balances. For drawing approval binding, record authority, basis, effective interval and edition; a proposal or superseded approval does not change rights, disclosure or financial state. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped drawings source references
   ↓
Qualify drawing approval binding in partnerships drawings
   ↓
Authorized partnerships drawings reviewer
~~~

# Scalability

Page by the stable drawing approval binding identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior drawing approval binding readback state unchanged. Never infer a pass.

# Serialization

Version `partner_id`, `capital_method`, `commitment_ref`, `actual_effect_ref`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P02, verify the exact drawing approval binding evidence and independent status. USD100 committed and USD60 received remain USD100 committed, USD60 proven and USD40 outstanding; a separate USD20 partner loan does not increase capital.
