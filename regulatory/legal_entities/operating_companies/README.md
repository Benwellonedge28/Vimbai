# Ownership

This file owns the proposed operating companies directory catalogue under `regulatory/legal_entities/operating_companies/README.md` (file-level architecture inventory line 34830). Register responsibility: Define scope, owner and boundaries for operating companies. Canonical owner/reference: **Regulatory governance (proposed)**. Consumers: Identity; Ownership; Tenancy. This is a planned document contract, not evidence of an implemented feature.

# Does not own

This file does not own law interpretation, regulatory determinations, actual licences or authorisations, jurisdiction semantics, Identity or Security decisions, workflow execution, financial postings, payments, deployment or external communication. Identity; Ownership; Tenancy retain their authoritative responsibilities.

# Invariants

Catalogue entity and registration reference without authorizing operation. Preserve explicit jurisdiction, entity and activity scope where supplied; an absent source, conflict, unknown status or unreviewed record is not permission.

# Integration

```text
qualified human-reviewed source or evidence references
   ↓
operating companies directory catalogue
   ↓
Identity; Ownership; Tenancy consuming reference metadata
```

Consumer actions require their own qualification; this module's output is documentary metadata only.

# Scalability

No semantic limit is imposed on eligible operating companies reference records. Configured pagination and resource budgets may return explicitly incomplete catalogues; an omitted record cannot establish absence.

# Determinism

The exact scoped record identity, source edition, legal effective-time reference and recording-time reference are immutable inputs. The same reviewed edition produces the same reference projection; corrections append a superseding edition rather than reinterpret history using ambient time.

# Resource safety

Classification: Internal; publish only approved nonconfidential content. Confidential evidence remains outside Git; use only approved opaque references and minimum necessary fields. Use bounded inspection, cancellation and no live regulatory, security, identity or financial operation.

# Errors

Report unknown source or review, scope mismatch, conflict, stale or unsupported edition and incomplete result separately. No error, missing reference or stale record qualifies legal status, release or customer authority.

# Serialization

Version the operating companies reference envelope with `operating_entity_ref`, `registration_evidence_ref`, stable scoped identity, source and review/approval references, evidence status, effective-time/recording-time references and supersession lineage. Explicitly distinguish unknown, null and source-supplied values. Do not include personal or confidential evidence payloads.

# Testing

[REG131-LEGAL-ENTITIES-OPERATING-COMPANIES-README] Proposed synthetic/offline fixture: E1 missing registration evidence remains unresolved. Verify exact identities, source edition, scope and status, and that no permissions or business effects follow. Register acceptance criteria: Versioned; source and approval references; reject unresolved references; no implicit authorization. Feature acceptance **NotRun**.
