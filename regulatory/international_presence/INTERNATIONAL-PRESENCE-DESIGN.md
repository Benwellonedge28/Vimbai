# Ownership

This file owns the proposed international presence owner design under `regulatory/international_presence/INTERNATIONAL-PRESENCE-DESIGN.md` (file-level architecture inventory line 1543). Register responsibility: Specify international presence scope, data contract, lifecycle and integration boundaries. Canonical owner/reference: **Regulatory governance (proposed)**. Consumers: Compliance; Workflow; relevant domain owner. This is a planned document contract, not evidence of an implemented feature.

# Does not own

This file does not own law interpretation, regulatory determinations, actual licences or authorisations, jurisdiction semantics, Identity or Security decisions, workflow execution, financial postings, payments, deployment or external communication. Compliance; Workflow; relevant domain owner retain their authoritative responsibilities.

# Invariants

Keep establishment and corporate relationship references separate from reviewed cross-border requirements; no permission inference. Define draft → source-recorded → reviewed → superseded reference states; only externally approved references may be published and the owning consumer must independently qualify them. Preserve explicit jurisdiction, entity and activity scope where supplied; an absent source, conflict, unknown status or unreviewed record is not permission.

# Integration

```text
qualified human-reviewed source or evidence references
   ↓
international presence owner design
   ↓
Compliance; Workflow; relevant domain owner consuming reference metadata
```

Consumer actions require their own qualification; this module's output is documentary metadata only.

# Scalability

No semantic limit is imposed on eligible international presence reference records. Configured pagination and resource budgets may return explicitly incomplete catalogues; an omitted record cannot establish absence.

# Determinism

The exact scoped record identity, source edition, legal effective-time reference and recording-time reference are immutable inputs. The same reviewed edition produces the same reference projection; corrections append a superseding edition rather than reinterpret history using ambient time.

# Resource safety

Classification: Internal; publish only approved nonconfidential content. Confidential evidence remains outside Git; use only approved opaque references and minimum necessary fields. Use bounded inspection, cancellation and no live regulatory, security, identity or financial operation.

# Errors

Report unknown source or review, scope mismatch, conflict, stale or unsupported edition and incomplete result separately. No error, missing reference or stale record qualifies legal status, release or customer authority.

# Serialization

Version the international presence reference envelope with `presence_catalogue_ref`, `entity_jurisdiction_scope`, stable scoped identity, source and review/approval references, evidence status, effective-time/recording-time references and supersession lineage. Explicitly distinguish unknown, null and source-supplied values. Do not include personal or confidential evidence payloads.

# Testing

[REG131-INTERNATIONAL-PRESENCE-INTERNATIONAL-PRESENCE-DESIGN] Proposed synthetic/offline fixture: E1/J1 branch reference present; E1/J2 authorization unresolved. Supersede the older synthetic edition while retaining both provenance records. Verify exact identities, source edition, scope and status, and that no permissions or business effects follow. Register acceptance criteria: Versioned; source and approval references; reject unresolved references; no implicit authorization. Feature acceptance **NotRun**.
