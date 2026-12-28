# figures.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Small readers shared by the budgeting files.

| Rule | Where it is tested |
| --- | --- |
| A missing rate is zero; one that cannot be read, such as `5%`, is an error | `a_rate_that_is_absent_counts_as_nothing` |

**Contract:** TRUST7-065 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/figures.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Preserve exact amount, currency, scenario and provenance for every figure.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BudgetFigureCurrencyMismatch prevents aggregation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-065-A1

Equal digits in two currencies cannot create consolidated value without approved conversion. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Exact budgeting figure admission

### Ownership

This file owns Exact budgeting figure admission as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Pinned shared figures parser returns zero for absent or unreadable rates, while rounded serializes an exact decimal as a fixed two-place display string. Preserve legacy adapters, but a qualified read must carry KnownZero, Absent and Invalid distinctly, plus original precision and field provenance.

### Integration

~~~text
Budgeting owner evidence
   ↓
Exact budgeting figure admission
   ↓
Exact budgeting figure admission consumer with a pinned Book scope
~~~

### Scalability

Admit bounded source rows and exact-unit work before processing; keep explicit incomplete coverage

### Determinism

Pin scope, policy version and source ordering; original source IDs survive replay

### Resource safety

Use checked arithmetic and cancellation without partial qualified publication

### Errors

Missing or mismatched evidence yields a typed unresolved state without downstream business effects

### Serialization

Version amount, currency, unit, snapshot and provenance separately from compatibility presentation

### Testing

**Proposed; NotRun.** With USD100 basis, approved exact string 0 is a known zero factor; absent growth and supplied malformed growth are respectively MissingAssumption and InvalidRate, with no qualified scenario. Exact 0.005 preserves 0.005 for calculations even if presentation displays a rounded value.


---

## Candidate 109: planned canonical flat-root migration design

# Ownership

This file owns the figures module surface contract for Budgeting `figures`. The planned target `src/figures/mod.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at source line 2160.

The future planned module rust/crates/domains/budgeting/src/figures/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BUDGETING-DESIGN.md) line 2160.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Line identity uses stable qualified dimensions, not account label alone. Draft, approved and operative versions are distinct. Exact zero is a permissible planned value and differs from absent or invalid; publish no version before scope and required approvals qualify. Expose declared child interfaces: `allocation_residual.rs`, `budget_amount.rs`, `budget_percentage.rs`, `budget_quantity.rs`, `budget_ratio.rs`, `budget_rounding_policy.rs`, `legacy_figures_adapter.rs`, `numerical_validation.rs`, `undefined_ratio.rs`. Importing them does not authorize a mutation. Keep the [existing flat module](figures.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: Figure facade metadata preserves exact supplied measure units, source cuts, and observed versus proposed status independently of arithmetic or financial decisions. Preserve existing flat interface until source-compatible atomic migration is independently qualified. Direct child designs (not source): [allocation_residual.rs.md](figures/allocation_residual.rs.md), [budget_amount.rs.md](figures/budget_amount.rs.md), [budget_percentage.rs.md](figures/budget_percentage.rs.md), [budget_quantity.rs.md](figures/budget_quantity.rs.md), [budget_ratio.rs.md](figures/budget_ratio.rs.md), [budget_rounding_policy.rs.md](figures/budget_rounding_policy.rs.md), [legacy_figures_adapter.rs.md](figures/legacy_figures_adapter.rs.md), [numerical_validation.rs.md](figures/numerical_validation.rs.md), [undefined_ratio.rs.md](figures/undefined_ratio.rs.md).

# Integration

```text
qualified planning requests and approved fiscal/Book references
   ↓
figures module surface
   ↓
versioned budget definitions and readers
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible figures module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidScope`, `ApprovalMissing`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetId`, `LineId`, `Scope`, `Edition`, `Currency`, `Period`, `DimensionKeys`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock figure F1 is supplied as USD5 at cut C2 and F2 as missing amount, both in source revision 1. Compare legacy and planned metadata views for exact typed values, zero/missing distinction and unchanged public import names; no financial effect.


Apply [A](../BUDGETING-ACCEPTANCE-154.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/budgeting/src/figures.rs` to the master-planned future façade `rust/crates/domains/budgeting/src/figures/mod.rs` (master `rust/crates/domains/budgeting/BUDGETING-DESIGN.md:2160`). The current flat module remains the single active implementation. Current source SHA-256: `91593811ea35571bb8a44819529aecdc922a0df5cdb28850f35f1fdc7cc694b9`, predecessor design SHA-256: `1d1306153ccc2efada71c3a96db335d5fc88ba314f0a266f48093525f2762ac0`. The current owner contract describes: Preserve exact amount, currency, scenario and provenance for every figure.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 9 of 9 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `figures.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `one` (L16), `hundred` (L21), `amount` (L26), `rate` (L32), `rounded` (L37), `r2` (L42), `money` (L47).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
figures flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`budget_amount.rs.md`](figures/budget_amount.rs.md) (SHA-256 `b881812aee1e826826d30287d13b2cccfd3f317b188d27ca3f76d9a1a7bedd9f`).
- [`budget_ratio.rs.md`](figures/budget_ratio.rs.md) (SHA-256 `eb7296858db175165fd61cbb8e7d549a6425d2c03fd455e0777ad74bf59ffcdf`).
- [`budget_percentage.rs.md`](figures/budget_percentage.rs.md) (SHA-256 `3d6fd6079ed70c21700ab3ef1aa6215b29f50b8009055b100095440f21c3311f`).
- [`budget_quantity.rs.md`](figures/budget_quantity.rs.md) (SHA-256 `4eca7d0afe1ab090d192613dd41e832021fff4c52cf551b5f1c4f373130b16cf`).
- [`budget_rounding_policy.rs.md`](figures/budget_rounding_policy.rs.md) (SHA-256 `d4e050d7fd76ffb2868d54bd9ef9e25a0fa8dbe9080a05f9269249b9b28b709e`).
- [`allocation_residual.rs.md`](figures/allocation_residual.rs.md) (SHA-256 `8c7933cac9906fa329df687a18a3c31af6947661e336f7c94da1f05373045518`).
- [`undefined_ratio.rs.md`](figures/undefined_ratio.rs.md) (SHA-256 `e43b31699e89d3a512e5e31129c6a8ebe004174cd7a9894652e89cbee4b6e1d7`).
- [`numerical_validation.rs.md`](figures/numerical_validation.rs.md) (SHA-256 `8f355f49568b27292a55214549084a19d03d92f77f4f988f7576be2f36f8493f`).
- [`legacy_figures_adapter.rs.md`](figures/legacy_figures_adapter.rs.md) (SHA-256 `3ea59485c14e32778debecaa7f2078354890e2be500991aaf1d4bef9c3c4f705`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-4714 (NotRun).** Compare the pinned `one` declaration at source line 16 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `an_amount_that_is_not_a_number_is_refused`, `a_rate_that_is_absent_counts_as_nothing`, `an_answer_figure_keeps_two_places`, `a_hundred_and_a_one_are_what_the_arithmetic_expects` No source migration, build, or runtime acceptance was performed.
