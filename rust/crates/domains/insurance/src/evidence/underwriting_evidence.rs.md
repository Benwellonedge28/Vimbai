<!-- Qualify underwriting evidence in insurance evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns underwriting evidence administrative evidence status, stable source links and retained decisions in insurance evidence.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Resolve uncertain writes by original operation; verify scoped record mappings before cutover, not just counts. For underwriting evidence, require current scoped access and report the evidence edition and cutoff; redact protected contents before export and keep not-run distinct from empty. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped evidence source references
   ↓
Qualify underwriting evidence in insurance evidence
   ↓
Authorized insurance evidence reviewer
~~~

# Scalability

Page by the stable underwriting evidence identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior underwriting evidence readback state unchanged. Never infer a pass.

# Serialization

Version `original_operation_id`, `source_revision`, `checkpoint`, `effect_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 I08, verify the exact underwriting evidence evidence and independent status. At restart after a claim decision write but before response, recover the existing decision once. Migration retaining counts but changing beneficiary links is blocked.
