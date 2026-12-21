# cost_calculations.rs design contract

**Contract:** TRUST8-060 · **Owner lane:** Costing · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/cost_calculations.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Pass exact typed bounded operands and allocation policy to calculation owner. Keep source costs and provenance in Costing.

## Boundary and compatibility

Costing owns cost interpretation, not asset record, inventory and durable financial effect authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CostCalculationContextMissing refuses incomparable inputs. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-060-A1

Equal displayed amounts with different currencies cannot aggregate without qualified FX basis. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Reconcile historical components with recorded totals

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `a5f3f26a3b9ce5b6521ca3d2b40e28177a67a6ad`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Costing owner

**Typed input and preconditions:** Book, stable CostCalculationId, ProductOrProcessRef, components revision and method; pinned shared record implementation and recomputed breakdown..

**Required result:** Preserve original stored total and recomputed exact value as distinct observations; only matched basis qualifies.

**Failure/no-effect boundary:** No silent correction or company-only legacy response promoted to validated Book scope.

**Acceptance cases (NotRun):**

- B113-19-A: Admitted exact components preserve smallest decimal digit.
- B113-19-B: Mismatched historic total stays visible separately and blocks qualified calculation.


## Reconciled implementation contract: Qualified unit-cost quantity

### Ownership

This file owns Qualified unit-cost quantity as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Legacy create normalizes absent or nonpositive integer quantities to one and projects six decimals; preserve the compatibility view, but a protected result requires a positive explicitly qualified quantity with UOM. Keep exact component sum and derivation lineage.

### Integration

~~~text
Costing owner evidence
   ↓
Qualified unit-cost quantity
   ↓
Qualified unit-cost quantity consumer with a pinned Book scope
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

**Proposed; NotRun.** USD12 and quantity zero may display USD12 in the legacy response; the qualified view returns InvalidQuantity and emits no recognized cost. Quantity 3 with qualified unit evidence gives USD4.


---

## Candidate 110: planned canonical flat-root migration design

# Ownership

This file owns the cost calculations module surface contract for Costing `cost_calculations`. Planned target `src/cost_calculations/mod.rs` appears in the [pinned master](../COSTING-DESIGN.md) at source line 1848.

Future planned module rust/crates/domains/costing/src/cost_calculations/mod.rs represented here in the existing flat source companion; no parallel root or runtime migration. [Pinned master](../COSTING-DESIGN.md) line 1848.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Select a versioned registered formula by method and supply typed inputs. Vimbai Cost Accounting owns pure algorithms; a domain wrapper cannot implement competing formulas or turn a legacy float into authoritative exact output. Declare only these mapped child interfaces: `calculation_context.rs`, `calculation_execution.rs`, `calculation_input.rs`, `calculation_method_reference.rs`, `calculation_output.rs`, `calculation_reconciliation.rs`, `calculation_registry.rs`, `calculation_snapshot.rs`, `calculation_trace.rs`, `calculation_validation.rs`, `calculation_version.rs`, `cost_calculation_request.rs`, `cost_calculation_result.rs`. Registration does not execute work. The [current flat Rust module](cost_calculations.rs) must remain the only root until an atomic layout migration. Implement children under it first; activating `src/cost_calculations/mod.rs` alongside the flat root is invalid. Preserve all public exports and fixtures during any later move.

Reconciliation rule: The flat calculations source remains active; planned direct children describe supplied pure-calculation inputs and outputs rather than independently committing domain results. Exact direct child designs: `calculation_context.rs.md`, `calculation_execution.rs.md`, `calculation_input.rs.md`, `calculation_method_reference.rs.md`, `calculation_output.rs.md`, `calculation_reconciliation.rs.md`, `calculation_registry.rs.md`, `calculation_snapshot.rs.md`, `calculation_trace.rs.md`, `calculation_validation.rs.md`, `calculation_version.rs.md`, `cost_calculation_request.rs.md`, `cost_calculation_result.rs.md`.

# Integration

```text
current Costing request and approved calculation adapter
   ↓
cost calculations module surface
   ↓
calculation result review
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate cost calculations module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`MethodUnavailable`, `UnsupportedPrecision`, `UnqualifiedOutput`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `MethodId`, `MethodEdition`, `InputEvidence`, `ExactInputs`, `Currency`, `Dimension`, `ResultKind`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Fixture Q1 lacks calculation result while Q2 returns exact zero; thirteen direct children preserve each outcome and unchanged existing imports.

Use [X](../COSTING-ACCEPTANCE-149.md#x) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/costing/src/cost_calculations.rs` to the master-planned future façade `rust/crates/domains/costing/src/cost_calculations/mod.rs` (master `rust/crates/domains/costing/COSTING-DESIGN.md:1848`). The current flat module remains the single active implementation. Current source SHA-256: `54f16345fbde58802daff6e40d245c18985d693c12314cf95040b6b73f51c989`, predecessor design SHA-256: `e9499695691e81d89c4098645c244e527a3bc07b9927c7e1521937e745ceaeac`. The current owner contract describes: Pass exact typed bounded operands and allocation policy to calculation owner. Keep source costs and provenance in Costing.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 13 of 13 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `cost_calculations.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `create_calculation` (L132), `calculations` (L178), `breakdown` (L211), `summary` (L245).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
cost_calculations flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`cost_calculation_request.rs.md`](cost_calculations/cost_calculation_request.rs.md) (SHA-256 `d9b4b3c028ec26d09ad0ba7ed358ea2d8dcc46b7c6743c1c769e926b1a43f050`).
- [`cost_calculation_result.rs.md`](cost_calculations/cost_calculation_result.rs.md) (SHA-256 `0615d619559294f3bc78a8d5932c8c0bc555c8210ba204282ec067ae60fed82b`).
- [`calculation_method_reference.rs.md`](cost_calculations/calculation_method_reference.rs.md) (SHA-256 `2fa4c6ebfbd7cf1f50e32988624901bec8e468dd8f5a3d50b7b587cb8f8afafd`).
- [`calculation_registry.rs.md`](cost_calculations/calculation_registry.rs.md) (SHA-256 `94daa292b0e50378c04a6732da93fbc6fa8e0f095bf52ea37cdb6edf884d35b0`).
- [`calculation_input.rs.md`](cost_calculations/calculation_input.rs.md) (SHA-256 `0d9cd05f45a30b61466284918c84f3a65582dc3950ff9e9c4e56999134f2d6af`).
- [`calculation_output.rs.md`](cost_calculations/calculation_output.rs.md) (SHA-256 `402c7366f4e84566bb838195b49c49507ab2f035c5f9edb025f1465b37aab3bf`).
- [`calculation_context.rs.md`](cost_calculations/calculation_context.rs.md) (SHA-256 `2d1c11834ee0c3c9cfa8d5e6790464ca2de9d217513933e04bd9382a0ff981ba`).
- [`calculation_execution.rs.md`](cost_calculations/calculation_execution.rs.md) (SHA-256 `52e99e3502edc3b62eb1a666d8ddb1a7f3eb312d02507827f1367d663be0d288`).
- [`calculation_version.rs.md`](cost_calculations/calculation_version.rs.md) (SHA-256 `f5219e963f41c48a621cdfb6969970c72dc3c9bb6cc26f408b83ae435d068799`).
- [`calculation_trace.rs.md`](cost_calculations/calculation_trace.rs.md) (SHA-256 `24b4112eb7c8917e696ee543dd414bee2a7ab9cf6639c8485510e04b1483e854`).
- [`calculation_snapshot.rs.md`](cost_calculations/calculation_snapshot.rs.md) (SHA-256 `a9d666bc6a0e5155353175b1b61e6e4d74d9f5b2265470bb46a0833827c222e2`).
- [`calculation_validation.rs.md`](cost_calculations/calculation_validation.rs.md) (SHA-256 `edb442f886bc355b615fdab42423d31ffd013924c33783ffc28ce214efb38b3d`).
- [`calculation_reconciliation.rs.md`](cost_calculations/calculation_reconciliation.rs.md) (SHA-256 `2e75331f84a639e94f7f4f069c861591920358572cf6864d968ffdbe0181988f`).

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

**Proposed EXT142-FACADE-5199 (NotRun).** Compare the pinned `create_calculation` declaration at source line 132 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_calculation_totals_its_components_exactly`, `a_long_component_is_not_rounded_on_its_way_through`, `a_zero_quantity_still_has_a_unit_cost`, `a_calculation_needs_a_product_and_a_company`, `a_breakdown_groups_the_components_by_cost_type`, `a_breakdown_of_someone_elses_calculation_is_not_found`, `a_summary_with_nothing_in_it_reports_zeros_not_an_error`, `a_summary_sums_the_companys_calculations_only` No source migration, build, or runtime acceptance was performed.
