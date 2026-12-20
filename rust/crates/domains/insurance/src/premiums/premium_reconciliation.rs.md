<!-- Qualify premium reconciliation in insurance premiums; planned design only, no implementation claimed. -->

# Ownership

This file owns premium reconciliation administrative evidence status, stable source links and retained decisions in insurance premiums.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Compare expected obligation, verified receipts and applied amounts at common cut, exposing unmatched difference. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped premiums source references
   ↓
Qualify premium reconciliation in insurance premiums
   ↓
Authorized insurance premiums reviewer
~~~

# Scalability

Page by the stable premium reconciliation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior premium reconciliation readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file IPX05: Approval is USD850 but only USD300 authoritative cash confirmation is present. Expected: Show USD300 confirmed and USD550 outstanding. Approval, payment, and posting each require independent evidence. At Rev176 I08, verify the exact premium reconciliation evidence and independent status. At restart after a claim decision write but before response, recover the existing decision once. Migration retaining counts but changing beneficiary links is blocked.
