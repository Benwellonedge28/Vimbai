<!-- Qualify quotation acceptance in insurance quotations; planned design only, no implementation claimed. -->

# Ownership

This file owns quotation acceptance administrative evidence status, stable source links and retained decisions in insurance quotations.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Require exact quote version and expiry check, rejecting changed terms rather than binding newer price. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped quotations source references
   ↓
Qualify quotation acceptance in insurance quotations
   ↓
Authorized insurance quotations reviewer
~~~

# Scalability

Page by the stable quotation acceptance identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior quotation acceptance readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file IPX07: An insurer acknowledges policy application or sends a quotation but not binding proof. Expected: Show proposed/acknowledged, never covered or paid. Stale quotation acceptance cannot issue a policy. At Rev176 I01, verify the exact quotation acceptance evidence and independent status. An agent for Book A references the same party in Book B; admission refuses the role without creating a policy or disclosing Book B.
