<!-- Analytics report snapshot reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the report snapshot reference contract for Analytics `reporting_integration`. Planned target `src/reporting_integration/report_snapshot_reference.rs` appears in the pinned master at source line 2709.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Analytics supplies a read-only dataset and provenance. Reporting owns layout and issue state; confirmed delivery needs independently accepted evidence. A rendered table cannot upgrade result completeness. Bind the report snapshot reference to the qualified owner and exact immutable revision. It can explain a result but cannot promote an unknown source, grant access or perform a business effect.

# Integration

~~~text
qualified analytical results and scope proofs
   ↓
Analytics report snapshot reference contract
   ↓
Reporting publication workflows
~~~

# Scalability

No semantic limit is imposed on eligible report snapshot reference inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `IncompleteDataset`, `EditionMismatch`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `ResultId`, `PublicationEdition`, `SnapshotId`, `Scope`, `Completeness`, `DatasetRefs`, `DeliveryEvidence`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** Render a partial aggregate and retain its visible limitation. A later approved export is recorded separately; no receiver acceptance can be inferred from creation or dispatch. Verify the report snapshot reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
