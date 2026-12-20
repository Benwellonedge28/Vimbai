<!-- Qualify corrective action in compliance remediation / actions; planned design only, no implementation claimed. -->

# Ownership

This file owns corrective action administrative evidence status, stable source links and retained decisions in compliance remediation / actions.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Append authorized action applied to exact finding scope and control revision; document closure prerequisites. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped remediation / actions source references
   ↓
Qualify corrective action in compliance remediation / actions
   ↓
Authorized compliance remediation / actions reviewer
~~~

# Scalability

Page by the stable corrective action identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior corrective action readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable measurement or obligation revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file EC69-12: Owner marks corrective work complete without retest; later independent retest passes against newer revision. Expected: Closure requires verified evidence for the actual corrective version; old or wrong-scope results cannot close it. At Rev176 M, verify the exact corrective action evidence and independent status. Management records a correction as done, but independent retest still fails. Keep the issue open; no automatic punitive decision or false closure.
