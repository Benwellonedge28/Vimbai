<!-- Qualify incomplete contribution in pensions recovery; planned design only, no implementation claimed. -->

# Ownership

This file owns incomplete contribution administrative evidence status, stable source links and retained decisions in pensions recovery.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Look up original receipt then application separately; retry only unresolved phase without creating another contribution. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped recovery source references
   ↓
Qualify incomplete contribution in pensions recovery
   ↓
Authorized pensions recovery reviewer
~~~

# Scalability

Page by the stable incomplete contribution identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior incomplete contribution readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file IPX16: Financial outcome response is lost after approval or allocation was committed. Expected: Recover by original operation identity and owner receipt; report unknown when lookup fails and never duplicate irreversible work. At Rev176 P08, verify the exact incomplete contribution evidence and independent status. Record counts agree but two members' balances were swapped; block cutover. A replay after losing a committed reply must return the original allocation without a second change.
