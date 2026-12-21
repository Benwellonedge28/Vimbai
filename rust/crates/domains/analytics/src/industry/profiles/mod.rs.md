<!-- Src Industry Profiles module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named profiles module interfaces, including `agriculture.rs`, `banking.rs`, `construction.rs`, `custom.rs`, `education.rs`, `energy.rs`, `healthcare.rs`, `hospitality.rs`, `insurance.rs`, `manufacturing.rs`, `mining.rs`, `professional_services.rs`, `public_administration.rs`, `retail.rs`, `technology.rs`, `telecommunications.rs`, `transport.rs`, `wholesale.rs`. The pinned owner design declares `src/industry/profiles/mod.rs` at line 2409.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

A measure declares grain, dimensions, units, aggregation class and owner. Ratios aggregate eligible numerators and denominators, not averages of subgroup ratios. Metric version changes cannot rewrite cached historical results. Expose these mapped children: `agriculture.rs`, `banking.rs`, `construction.rs`, `custom.rs`, `education.rs`, `energy.rs`, `healthcare.rs`, `hospitality.rs`, `insurance.rs`, `manufacturing.rs`, `mining.rs`, `professional_services.rs`, `public_administration.rs`, `retail.rs`, `technology.rs`, `telecommunications.rs`, `transport.rs`, `wholesale.rs`. Module import does not execute work. Expose each previously verified child interface only in its declared role: `agriculture.rs`, `banking.rs`, `construction.rs`, `custom.rs`, `education.rs`, `energy.rs`, `healthcare.rs`, `hospitality.rs`, `insurance.rs`, `manufacturing.rs`, `mining.rs`, `professional_services.rs`, `public_administration.rs`, `retail.rs`, `technology.rs`, `telecommunications.rs`, `transport.rs`, `wholesale.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved metric definitions and source schemas
   ↓
Src Industry Profiles module boundary
   ↓
dataset and analysis consumers
~~~

# Scalability

No semantic limit is imposed on eligible industry / profiles module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `DefinitionMissing`, `IncompatibleGrain`, `UndefinedRatio`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `Edition`, `FactGrain`, `Unit`, `AggregationKind`, `Scope`, `EffectivePeriod`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. Two groups have 1/2 and 9/10 coverage. Qualified overall coverage is 10/12, not 70%. A zero denominator is undefined; unknown is distinct from zero. In a synthetic composition fixture, import each previously qualified child (`agriculture.rs`, `banking.rs`, `construction.rs`, `custom.rs`, `education.rs`, `energy.rs`, `healthcare.rs`, `hospitality.rs`, `insurance.rs`, `manufacturing.rs`, `mining.rs`, `professional_services.rs`, `public_administration.rs`, `retail.rs`, `technology.rs`, `telecommunications.rs`, `transport.rs`, `wholesale.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
