## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Revisions over time.

<!-- Src Historical module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named historical module interfaces, including `amendment_lineage.rs`, `contract_revision.rs`, `effective_history.rs`, `historical_obligation.rs`, `knowledge_history.rs`. The pinned owner design declares `src/historical/mod.rs` at line 1216.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `amendment_lineage`, `contract_revision`, `effective_history`, `historical_clause`, `historical_contract`, `historical_obligation`, `historical_resolution`, `knowledge_history`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal. Expose each previously verified child interface only in its declared role: `amendment_lineage.rs`, `contract_revision.rs`, `effective_history.rs`, `historical_obligation.rs`, `knowledge_history.rs`. Importing the group dispatches no work.

# Integration

~~~text
Pinned append-only contract evidence
   ↓
Src Historical module boundary
   ↓
Historical contract reconstruction
~~~

# Scalability

No semantic limit is imposed on valid historical records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by effective time, recorded edition and stable supersession or dispute ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage scoped dated changes without mutating historical reference or automatically carrying out remedies.

# Errors

Use typed StaleRevision / PrecedenceConflict / Disputed / ScopeMismatch outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `contract_ref`, `effective_cutoff`, `recorded_cutoff`, `revision`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Amendments, restrictions and disputes (NotRun). An authorized later amendment changes scope for a future period. Historical readers still see original terms at their recorded cutoff. One disputed obligation does not suspend unrelated obligations, and an approved limited termination preserves evidenced surviving terms. Apply only independently verified owner disposition, no automatic remedy, refund or accounting adjustment. In a synthetic composition fixture, import each previously qualified child (`amendment_lineage.rs`, `contract_revision.rs`, `effective_history.rs`, `historical_obligation.rs`, `knowledge_history.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
