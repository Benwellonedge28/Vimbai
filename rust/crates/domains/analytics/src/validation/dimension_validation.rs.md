<!-- Analytics dimension validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the dimension validation contract for Analytics `validation`. Planned target `src/validation/dimension_validation.rs` appears in the pinned master at source line 3391.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no publication, authority change, financial effect or mutation of owner records.

# Invariants

Trace the exact scoped input revisions and omitted populations. Distinguish not run, incomplete, complete empty and complete zero. An observation considered accurate can still belong to the wrong scope or period. Dimension validation applies to qualified rows at explicit grain. Preserve ordering and stable IDs between pages, and do not widen scope to resolve an ambiguous dimension

# Integration

~~~text
qualified versioned fact sources
   ↓
Analytics dimension validation contract
   ↓
analytical lineage and publication gates
~~~

# Scalability

No semantic limit is imposed on eligible dimension validation inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write

# Errors

Return `CoverageUnknown`, `GrainMismatch`, `Blocked`, `DisputedObservation`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable

# Serialization

Version `SourceOwner`, `DatasetId`, `SnapshotId`, `ObservationRef`, `IssueCode`, `Scope`, `Completeness`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: For a query of ten required inputs, nine available does not qualify a complete total. After all ten become available, ten observed zeroes publish VerifiedZero, not NotRun or Empty. Check the dimension validation boundary against the named owner proof.
