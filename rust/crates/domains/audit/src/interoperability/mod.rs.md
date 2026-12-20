<!-- Src Interoperability module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named interoperability module interfaces, including `evidence_mapping.rs`, `export_contract.rs`, `external_audit_reference.rs`, `finding_mapping.rs`, `import_contract.rs`, `procedure_mapping.rs`, `schema_reference.rs`. The pinned owner design declares `src/interoperability/mod.rs` at line 3461.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Every disclosure and export requires present permission, purpose, scoped fields and expected record version. A legal hold blocks disposal. Verify data and its access policy separately; never output hidden metadata or quietly restore revoked access. Expose only the mapped child interfaces from this root: `evidence_mapping.rs`, `export_contract.rs`, `exports/`, `external_audit_reference.rs`, `finding_mapping.rs`, `import_contract.rs`, `imports/`, `procedure_mapping.rs`, `schema_reference.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `evidence_mapping.rs`, `export_contract.rs`, `external_audit_reference.rs`, `finding_mapping.rs`, `import_contract.rs`, `procedure_mapping.rs`, `schema_reference.rs`. Importing the group dispatches no work.

# Integration

~~~text
current scoped authorization and protected evidence
   ↓
Src Interoperability module boundary
   ↓
authorized evidence reader, importer or case reviewer
~~~

# Scalability

No semantic limit is imposed on eligible interoperability module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `DisclosureDenied`, `AuthorityRevoked`, `RetentionHeld`, `ManifestIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AccessDecisionRef`, `SubjectScope`, `Purpose`, `ManifestRef`, `RecipientRef`, `HoldRef`, `DispositionStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. A hold prevents disposal despite expiry. A user whose grant was revoked after packaging cannot export that package or learn its protected names/counts. Use synthetic protected records. In a synthetic composition fixture, import each previously qualified child (`evidence_mapping.rs`, `export_contract.rs`, `external_audit_reference.rs`, `finding_mapping.rs`, `import_contract.rs`, `procedure_mapping.rs`, `schema_reference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
