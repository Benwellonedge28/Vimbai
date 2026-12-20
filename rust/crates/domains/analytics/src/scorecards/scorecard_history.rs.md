<!-- Analytics scorecard history contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the scorecard history contract for Analytics `scorecards`. Planned target `src/scorecards/scorecard_history.rs` appears in the pinned master at source line 1231.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Recommendations and signals remain inert; no execution capability, arbitrary remote action, or autonomous live changes. A target, observed value, missed data and independently accepted action remain distinguishable. Pin the declared scorecard history at entry; historical runs use the saved edition. Activation requires validation rather than a latest-version fallback.

# Integration

~~~text
qualified metric results and approved decision constraints
   ↓
Analytics scorecard history contract
   ↓
independent authorized decision owners
~~~

# Scalability

No semantic limit is imposed on eligible scorecard history inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `ConstraintUnknown`, `InsufficientEvidence`, `StaleResult`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `DecisionId`, `ResultSnapshot`, `AssumptionSet`, `ConstraintRef`, `RecommendationStatus`, `EvidenceRef`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** A cost-reduction recommendation has a projected USD 20 benefit and USD 5 estimated cost; only show assumptions and options. It cannot post, send, approve or move funds. Verify the scorecard history result tracks its own scoped evidence; an unavailable owner result stays unresolved.
