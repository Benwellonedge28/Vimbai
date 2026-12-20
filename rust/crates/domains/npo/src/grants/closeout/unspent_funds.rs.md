<!-- Qualify unspent funds in npo grants / closeout; planned design only, no implementation claimed. -->

# Ownership

This file owns unspent funds administrative evidence status, stable source links and retained decisions in npo grants / closeout.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Quantify restricted residual by currency and calculate obligation only from current terms evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped grants / closeout source references
   ↓
Qualify unspent funds in npo grants / closeout
   ↓
Authorized npo grants / closeout reviewer
~~~

# Scalability

Page by the stable unspent funds identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior unspent funds readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-08: Attempt closeout with USD 45 refundable and no settlement evidence. Expected: Remain open; reserve/refund intent is not repayment. At Rev176 N02, verify the exact unspent funds evidence and independent status. USD100 verified restricted to programme A; USD70 committed leaves USD30 eligible. Concurrent independent USD40 request cannot be fully accepted; programme B sees none available.
