<!-- Inventory cost layer identity contract; planned design only, no implementation claimed. -->

# Ownership

This file owns immutable scoped cost layer keys.

# Does not own

This file does not own effects or source facts outside its lane; no observation alone confirms title, payment or accounting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Preserve stable lot/layer IDs and distinct unit scope through split or correction.

# Integration

~~~text
authorized scoped stock and receipt evidence
   ↓
Inventory cost layer identity contract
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

**Proposed; NotRun.** IC87-03 (NotRun): Return two exact source units from a historical consumption against newly higher price. Expected: Restore historical eligible costs with original layer IDs; do not substitute latest cost. IC87-10 (NotRun): Migrate equal amounts with swapped lot, owner or historic receipt identities. Expected: Refuse activation despite totals; keep original source and staged mappings. Module-specific check: cost layer identity evidence preserves source edition and completeness; replay does not authorize a physical action.
