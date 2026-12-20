<!-- Qualify registration validation in departmental registry; planned design only, no implementation claimed. -->

# Ownership

This file owns registration validation administrative evidence, qualification and original identity links in departmental registry.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Require scoped uniqueness, complete governance inputs and eligible hierarchy before acceptance. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Keep registration validation status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped registry source references
   ↓
Qualify registration validation in departmental registry
   ↓
Authorized departmental registry reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete registration validation evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier registration validation evidence untouched; never promote to a pass.

# Serialization

Use versioned serialization for canonical department, aliases, effective dates and revision. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** At Rev176 D134-A, prove exactly the registration validation input and qualification status. **Preserve department ID and recheck scope.** Rename a department with active historical reports. Resolve original old-name alias at recorded interval while keeping one canonical ID. A second department with same code in another legal entity remains separate; among six Book contexts profile alone cannot read, mutate or grant membership.
