<!-- Inventory ownership reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns retained third-party claims and custody checks.

# Does not own

This file does not own effects or source facts outside its lane; no observation alone confirms title, payment or accounting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Check owner and custodian IDs per lot with native quantities, not only equal totals.

# Integration

~~~text
authorized scoped stock and receipt evidence
   ↓
Inventory ownership reconciliation contract
   ↓
qualified movement, custody or reporting consumers
~~~

# Scalability

No semantic limit is imposed on qualified stock positions or history. Apply explicit budgets and never silently truncate.

# Determinism

Pin stable identity, version, eligibility, units and ordering.

# Resource safety

Use Safe Rust, exact checked quantities, bounded reads and scoped cancellation.

# Errors

Distinguish invalid, incomplete, unauthorized, conflict and unknown outcome.

# Serialization

Encode scoped item/location/owner and source identity, exact units and cut; keep physical, commercial and financial effect classes distinct.

# Testing

**Proposed; NotRun.** IC87-01 (NotRun): Receive five owned lots and five supplier-consigned lots held at the same location. Expected: Physical custody 10, owned valuation only 5; no arrival-based title change. IC87-10 (NotRun): Migrate equal amounts with swapped lot, owner or historic receipt identities. Expected: Refuse activation despite totals; keep original source and staged mappings. Module-specific check: ownership reconciliation evidence preserves source edition and completeness; replay does not authorize a physical action.
