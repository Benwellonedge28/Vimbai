# Ownership

This file owns the proposed security owner design under `regulatory/security/SECURITY-DESIGN.md` (file-level architecture inventory line 37527). Register responsibility: Specify security scope, data contract, lifecycle and integration boundaries. Canonical owner/reference: **Regulatory governance (proposed)**. Consumers: Security; Access Control. This is a planned document contract, not evidence of an implemented feature.

# Does not own

This file does not own law interpretation, regulatory determinations, actual licences or authorisations, jurisdiction semantics, Identity or Security decisions, workflow execution, financial postings, payments, deployment or external communication. Security; Access Control retain their authoritative responsibilities.

# Invariants

Record reviewed security requirements only, without permissions, operational controls or trust decisions. Define draft → source-recorded → reviewed → superseded reference states; only externally approved references may be published and the owning consumer must independently qualify them. Preserve explicit jurisdiction, entity and activity scope where supplied; an absent source, conflict, unknown status or unreviewed record is not permission.

# Integration

```text
qualified human-reviewed source or evidence references
   ↓
security owner design
   ↓
Security; Access Control consuming reference metadata
```

Consumer actions require their own qualification; this module's output is documentary metadata only.

# Scalability

No semantic limit is imposed on eligible security reference records. Configured pagination and resource budgets may return explicitly incomplete catalogues; an omitted record cannot establish absence.

# Determinism

The exact scoped record identity, source edition, legal effective-time reference and recording-time reference are immutable inputs. The same reviewed edition produces the same reference projection; corrections append a superseding edition rather than reinterpret history using ambient time.

# Resource safety

Classification: Internal; publish only approved nonconfidential content. Confidential evidence remains outside Git; use only approved opaque references and minimum necessary fields. Use bounded inspection, cancellation and no live regulatory, security, identity or financial operation.

# Errors

Report unknown source or review, scope mismatch, conflict, stale or unsupported edition and incomplete result separately. No error, missing reference or stale record qualifies legal status, release or customer authority.

# Serialization

Version the security reference envelope with `security_requirement_catalogue_ref`, `policy_scope`, stable scoped identity, source and review/approval references, evidence status, effective-time/recording-time references and supersession lineage. Explicitly distinguish unknown, null and source-supplied values. Do not include personal or confidential evidence payloads.

# Testing

[REG131-SECURITY-SECURITY-DESIGN] Proposed synthetic/offline fixture: Q1 requirement and Q2 reviewed source reference not access grant. Supersede the older synthetic edition while retaining both provenance records. Verify exact identities, source edition, scope and status, and that no permissions or business effects follow. Register acceptance criteria: Versioned; source and approval references; reject unresolved references; no implicit authorization. Feature acceptance **NotRun**.
