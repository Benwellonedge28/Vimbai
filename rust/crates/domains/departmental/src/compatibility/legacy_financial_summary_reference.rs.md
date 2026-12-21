<!-- Qualify legacy financial summary reference in departmental compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns legacy financial summary reference administrative evidence, qualification and original identity links in departmental compatibility.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Legacy budget-minus-revenue and ratio values are not general evidence of recognized operating performance. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Keep legacy financial summary reference status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped compatibility source references
   ↓
Qualify legacy financial summary reference in departmental compatibility
   ↓
Authorized departmental compatibility reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete legacy financial summary reference evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier legacy financial summary reference evidence untouched; never promote to a pass.

# Serialization

Version the boundary fields `legacy_contract`, `record_ref`, `field_presence`, `source_revision`, `evidence_state`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** At Rev176 D136-D, prove exactly the legacy financial summary reference input and qualification status. **Compatibility and cutover (NotRun).** Two same-named departments have distinct stable IDs in the same Book. Import the same row count and USD total but map a historical allocation receipt to the wrong department. Block target activation; preserve source and re-run against a revised explicit mapping. Confirm old headcount control still returns equal shares where legacy does, and don't present it as measured allocation.
