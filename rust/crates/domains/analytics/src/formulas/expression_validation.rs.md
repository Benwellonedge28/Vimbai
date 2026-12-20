<!-- Analytics expression validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the expression validation contract for Analytics `formulas`. Planned target `src/formulas/expression_validation.rs` appears in the pinned master at source line 782.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

Use a closed typed expression plan; reject cycles and unsupported operations. Delegate mathematics to named calculation owners. No dynamically executed user code, implicit rounding or unsafe side effects. For expression validation, return the issue, impacted scope and deterministic completeness state. An empty collection does not prove execution.

# Integration

~~~text
approved typed analytical expressions and registered owner operations
   ↓
Analytics expression validation contract
   ↓
validated calculation adapters
~~~

# Scalability

No semantic limit is imposed on eligible expression validation inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `CycleDetected`, `UnsupportedOperation`, `UnitMismatch`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `FormulaId`, `MethodEdition`, `InputMeasureRefs`, `TargetUnit`, `PlanRevision`, `TraceRef`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** Reject dependency cycle A→B→A before evaluation. A valid plan cannot add an amount to a duration or silently publish a float as an exact amount. Verify the expression validation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
