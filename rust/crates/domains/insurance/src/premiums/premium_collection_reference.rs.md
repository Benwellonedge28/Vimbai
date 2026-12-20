<!-- Qualify premium collection reference in insurance premiums; planned design only, no implementation claimed. -->

# Ownership

This file owns premium collection reference administrative evidence status, stable source links and retained decisions in insurance premiums.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Attach Payments confirmation matching policy, installment and currency; request or callback alone insufficient. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped premiums source references
   ↓
Qualify premium collection reference in insurance premiums
   ↓
Authorized insurance premiums reviewer
~~~

# Scalability

Page by the stable premium collection reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior premium collection reference readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file IPX05: Approval is USD850 but only USD300 authoritative cash confirmation is present. Expected: Show USD300 confirmed and USD550 outstanding. Approval, payment, and posting each require independent evidence. At Rev176 I02, verify the exact premium collection reference evidence and independent status. A quoted USD100 premium remains unchanged after repricing; a mere quote grants no coverage. A bound policy with explicit zero limit covers zero, while an unknown limit blocks decision.
