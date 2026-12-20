<!-- Qualify policy terminated in insurance events; planned design only, no implementation claimed. -->

# Ownership

This file owns policy terminated administrative evidence status, stable source links and retained decisions in insurance events.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Resolve uncertain writes by original operation; verify scoped record mappings before cutover, not just counts. For policy terminated, carry reason and decision edition, applying only to the effective scope; correction or appeal creates a linked record and cannot delete prior evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped events source references
   ↓
Qualify policy terminated in insurance events
   ↓
Authorized insurance events reviewer
~~~

# Scalability

Page by the stable policy terminated identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior policy terminated readback state unchanged. Never infer a pass.

# Serialization

Version `original_operation_id`, `source_revision`, `checkpoint`, `effect_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 I08, verify the exact policy terminated evidence and independent status. At restart after a claim decision write but before response, recover the existing decision once. Migration retaining counts but changing beneficiary links is blocked.
