# Ownership

This file owns the directory boundary for customer classifications / protected customer groups source-linked descriptive records, including the record-specific qualifiers `group_rule_class_ref, reviewed_requirement_ref`. The file register supplies responsibility: Define scope, owner and boundaries for protected customer groups. Canonical owner/reference: Regulatory governance (proposed). Exact proposed inventory location: `regulatory/customer_classifications/protected_customer_groups/README.md` (file-level architecture line 629). Design target only, not implemented.

This README defines this directory’s owner boundary and the record contract expected of its later index, requirements and acceptance specifications, if listed. It is not a second legal source.

# Does not own

This file does not own legal interpretation or regulator approval, policy execution, accounting or payment calculations, access or identity decisions, workflows, security mechanisms, customer profiles, actual submissions or evidence collection. Qualified independent providers and existing domain owners remain authoritative. Regulatory retains only source-linked governance descriptors within its corporate requirement scope.

# Invariants

Protected customer groups records require the exact record-specific qualifiers `group_rule_class_ref, reviewed_requirement_ref` from source or independent owner evidence; these are distinct from display text and generic approval labels. Class definitions remain separate from personal classification or individual decision; absent applicability is unknown.

If a record exhibits group descriptor without applicable legal determination, classify it as unresolved or incomplete rather than infer an authoritative result. Record the explicit source, legal effective interval and recording time, scope, review and independent approval references; preserve conflicting or superseded records and distinguish unknown from permission. No feature availability is established by descriptor presence.

# Integration

```text
independently approved legal class descriptors and reviewed scope metadata
    ↓
customer classifications / protected customer groups — scope inventory
    ↓
Compliance; Workflow; relevant domain owner
```

The consumer receives structured descriptive evidence and explicit incompleteness, never an instruction to mutate financial records, grant permission, disclose data or execute regulatory action.

# Scalability

No semantic limit is imposed on independently referenced scoped records or editions. Configured operational page/work budgets delimit review batches; continuation retains scope and source edition. An incomplete inventory or evidence set remains incomplete instead of silently truncating. Preserve historical and effective time independently.

# Determinism

On equal inputs use stable source and group_rule_class_ref references, not display label, arrival order or directory presence. The same reviewed evidence cut and effective edition must produce the same descriptive result. Conflicting or ambiguous references remain explicit rather than selecting the first arrival.

# Resource safety

Use safe Rust for future consumers and checked bounded record processing. Keep confidential evidence outside Git; classification: Internal; publish only approved nonconfidential content. Retain only appropriate opaque references and approved nonconfidential metadata. Never serialize private data, perform external operations, or alter existing financial/Book records through review. Interrupted review preserves previously confirmed evidence.

# Errors

Distinguish missing source, unsupported edition, scope mismatch, unresolved reference, incomplete evidence, conflict, expired or superseded status, and unknown result. Report the relevant scoped reason without protected details; rejected or absent independent outcomes are never approval. No implicit authorization.

# Serialization

Planned descriptive fields: `group_rule_class_ref, reviewed_requirement_ref`, `source_ref`, `source_edition`, `scope_ref`, `effective_interval`, `recorded_at`, `review_ref`, `reported_status`, `completeness`. Stable identities are independent of aliases. Version the envelope and retain exact source references and effective/recorded times. Absent, Unknown, explicit negative and independently qualified results remain different. Use existing shared data primitives and authoritative owner references rather than parallel schemas or financial calculations.

# Testing

**Proposed file-specific acceptance (NotRun):** P4-174: Construct isolated synthetic protected customer groups descriptor A with a source reference and the condition: group descriptor without applicable legal determination. Expected: scope unknown; no individual membership inference. Preserve A as a scoped record, expose only its qualified descriptive status, and assert no independent owner records or financial effects change.

Static design checks verify path and scope, not runtime behavior. Original acceptance requirement: Versioned; source and approval references; reject unresolved references; no implicit authorization. Official legal-source verification, applicable qualified review, implementation tests and owner acceptance remain unperformed; no country or activity is authorized.
