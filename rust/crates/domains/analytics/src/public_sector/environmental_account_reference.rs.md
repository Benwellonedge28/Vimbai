<!-- Analytics environmental account reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the environmental account reference contract for Analytics `public_sector`. Planned target `src/public_sector/environmental_account_reference.rs` appears in the pinned master at source line 2369.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Qualify denominator, source, time basis and scope for the named metric. Respect sector evidence and approved disclosure; role eligibility and data access are distinct. Missing sector data is not measured zero, and recommendations are not a legal or accounting determination. Bind the environmental account reference to the qualified owner and exact immutable revision. It can explain a result but cannot promote an unknown source, grant access or perform a business effect.

# Integration

~~~text
qualified operational or sector evidence
   ↓
Analytics environmental account reference contract
   ↓
scoped measurements and reviewers
~~~

# Scalability

No semantic limit is imposed on eligible environmental account reference inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `SourceUnavailable`, `PopulationMismatch`, `ScopeRestricted`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `SubjectRef`, `PopulationRef`, `MetricEdition`, `Unit`, `Period`, `SourceEvidence`, `DisclosureStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** Two time periods use different eligible cohorts; do not publish a growth comparison until comparable cohorts are defined. A missing meter reading is unresolved even when other sites report zero. Verify the environmental account reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
