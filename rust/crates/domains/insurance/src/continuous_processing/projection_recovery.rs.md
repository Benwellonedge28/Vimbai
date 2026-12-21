<!-- Qualify projection recovery in insurance continuous processing; planned design only, no implementation claimed. -->

# Ownership

This file owns projection recovery administrative evidence status, stable source links and retained decisions in insurance continuous processing.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Resolve uncertain writes by original operation; verify scoped record mappings before cutover, not just counts. For projection recovery, pin the basis, model edition, exact input units, cutoff and observed-versus-assumed status. Revaluation appends a new result, never overwrites a prior qualified snapshot. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped continuous processing source references
   ↓
Qualify projection recovery in insurance continuous processing
   ↓
Authorized insurance continuous processing reviewer
~~~

# Scalability

Page by the stable projection recovery identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior projection recovery readback state unchanged. Never infer a pass.

# Serialization

Version `original_operation_id`, `source_revision`, `checkpoint`, `effect_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 I08, verify the exact projection recovery evidence and independent status. At restart after a claim decision write but before response, recover the existing decision once. Migration retaining counts but changing beneficiary links is blocked.
