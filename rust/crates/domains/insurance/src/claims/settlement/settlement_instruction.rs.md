<!-- Qualify settlement instruction in insurance claims / settlement; planned design only, no implementation claimed. -->

# Ownership

This file owns settlement instruction administrative evidence status, stable source links and retained decisions in insurance claims / settlement.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Record authorised instruction and operation identity without executing custody, treating response loss as unknown. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped claims / settlement source references
   ↓
Qualify settlement instruction in insurance claims / settlement
   ↓
Authorized insurance claims / settlement reviewer
~~~

# Scalability

Page by the stable settlement instruction identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior settlement instruction readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file IPX16: Financial outcome response is lost after approval or allocation was committed. Expected: Recover by original operation identity and owner receipt; report unknown when lookup fails and never duplicate irreversible work. At Rev176 I03, verify the exact settlement instruction evidence and independent status. Approve USD80 after adjudicating USD100; USD0 is verified received until evidence arrives. A later partial USD30 receipt leaves USD50 unsettled; replaying it leaves USD50.
