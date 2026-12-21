<!-- Qualify data quality report in insurance diagnostics; planned design only, no implementation claimed. -->

# Ownership

This file owns data quality report evidence, qualification and historical references in diagnostics.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Resolve uncertain writes by original operation; verify scoped record mappings before cutover, not just counts. For data quality report, require current scoped access and report the evidence edition and cutoff; redact protected contents before export and keep not-run distinct from empty. Keep this diagnostics outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified diagnostics input for data quality report
   ↓
Qualify data quality report in insurance diagnostics
   ↓
Authorized insurance diagnostics reviewer
~~~

# Scalability

Page data quality report by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact data quality report evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior data quality report unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `original_operation_id`, `source_revision`, `checkpoint`, `effect_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise Rev176 I08 against the named data quality report evidence kind: At restart after a claim decision write but before response, recover the existing decision once. Migration retaining counts but changing beneficiary links is blocked.
