# absorption.rs design contract

**Contract:** TRUST8-058 · **Owner lane:** Costing · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/absorption.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind approved exact cost pool and admitted driver units before calculating rate; preserve undistributed remainder.

## Boundary and compatibility

Costing owns cost interpretation, not asset record, inventory and durable financial effect authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CostDriverBaseInvalid refuses unsupported or zero denominator. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-058-A1

12 for 3 units gives 4 and 0 units gives no rate. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Bind derived valuation to stock cut

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `aaca6adc4b80c3ff6e5c3beaebc91ddeadaffa1c`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Costing pure derivation and Inventory owner evidence

**Typed input and preconditions:** BookId, ProductId, CostRevision, InventoryCut and typed available quantity; pinned cost and valuation endpoints read records..

**Required result:** Compute exact derived valuation on comparable basis with evidence; confirmed COGS requires distinct qualified owner result.

**Failure/no-effect boundary:** Latest cost does not certify inventory, period cut or booked COGS.

**Acceptance cases (NotRun):**

- B113-17-A: Three eligible units at USD2.50 gives derived USD7.50.
- B113-17-B: Wrong cut for same product remains unqualified without implicit rate substitution.


## Stock cost view uses accepted units only

### Ownership

This file owns valuation evidence from qualified owner quantities.

### Does not own

This file does not own owning Inventory or Ledger effects.

### Invariants

Legacy latest cost × reported closing stock is compatibility. Qualified valuation binds accepted quantity in exact scope and cutoff with qualified cost edition. Held or dispatched are not accepted; incomplete input retains provisional cost view and no accounting effect.

### Integration

~~~text
Qualified Inventory receipt quantity and cost basis
   ↓
Stock cost view uses accepted units only
   ↓
Valuation and Accounting input
~~~

### Scalability

Page stable product/site coverage.

### Determinism

Pin receipt lineage, unit and rate edition.

### Resource safety

Exact Money, no owner-data mutation.

### Errors

QuantityUnverified, ValuationEditionMismatch, CoverageIncomplete.

### Serialization

Receipt, product/site and exact quantity/cost provenance.

### Testing

**Proposed; NotRun.** 10 dispatched, 7 accepted × USD2 gives USD14 eligible; no stock/journal write.


---

## Candidate 110: planned canonical flat-root migration design

# Ownership

This file owns the absorption module surface contract for Costing `absorption`. Planned target `src/absorption/mod.rs` appears in the [pinned master](../COSTING-DESIGN.md) at source line 975.

Future planned module rust/crates/domains/costing/src/absorption/mod.rs represented here in the existing flat source companion; no parallel root or runtime migration. [Pinned master](../COSTING-DESIGN.md) line 975.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Keep denominator unit, actual and practical capacity, rate revision and exact amount together. Zero capacity is not a zero rate; a true zero numerator over positive capacity can produce zero. Fixed overhead treatment depends on the selected method and never mutates source costs. Declare only these mapped child interfaces: `absorption_cost_snapshot.rs`, `absorption_costing_policy.rs`, `absorption_costing_request.rs`, `absorption_costing_result.rs`, `absorption_reconciliation.rs`, `fixed_production_overhead.rs`, `historical_product_cost.rs`, `inventory_cost_candidate.rs`, `normal_capacity_reference.rs`, `product_cost_record.rs`, `product_cost_registry.rs`, `variable_production_overhead.rs`. Registration does not execute work. The [current flat Rust module](absorption.rs) must remain the only root until an atomic layout migration. Implement children under it first; activating `src/absorption/mod.rs` alongside the flat root is invalid. Preserve all public exports and fixtures during any later move.

Reconciliation rule: The flat absorption source remains the active root; planned facade records input basis, rate evidence and output allocation identity, preserving prior confirmed amount until independently qualified. Exact direct child designs: `absorption_cost_snapshot.rs.md`, `absorption_costing_policy.rs.md`, `absorption_costing_request.rs.md`, `absorption_costing_result.rs.md`, `absorption_reconciliation.rs.md`, `fixed_production_overhead.rs.md`, `historical_product_cost.rs.md`, `inventory_cost_candidate.rs.md`, `normal_capacity_reference.rs.md`, `product_cost_record.rs.md`, `product_cost_registry.rs.md`, `variable_production_overhead.rs.md`.

# Integration

```text
cost pool and capacity/currency evidence
   ↓
absorption module surface
   ↓
qualified costing snapshots
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate absorption module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UndefinedRate`, `IncompatibleUnit`, `UnqualifiedCapacity`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `PoolId`, `CapacityObservation`, `CapacityUnit`, `MethodRevision`, `ExactRate`, `AbsorbedAmount`, `Variance`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Fixture A1 supplied absorption result differs from proposal A2; twelve direct child contracts preserve exact amount and basis evidence without replacing prior confirmed result.

Use [F](../COSTING-ACCEPTANCE-149.md#f) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/costing/src/absorption.rs` to the master-planned future façade `rust/crates/domains/costing/src/absorption/mod.rs` (master `rust/crates/domains/costing/COSTING-DESIGN.md:975`). The current flat module remains the single active implementation. Current source SHA-256: `1229b9c0c7af49d5b183b5237dd1c7fc1bc81ce2803caa082da3fe87959c7db6`, predecessor design SHA-256: `def41d29c10f106caf4c8a9b3e3af48a39f9fdd2fb4dde0e37fa2b46b2b1f767`. The current owner contract describes: Bind approved exact cost pool and admitted driver units before calculating rate; preserve undistributed remainder.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 12 of 12 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `absorption.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `list_product_costs` (L23), `latest_product_cost` (L42), `stock_valuation` (L57), `record_product_cost` (L79), `calculate_product_cost` (L102), `absorb_overhead` (L136), `cost_plus_selling_price` (L159).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
absorption flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`absorption_costing_policy.rs.md`](absorption/absorption_costing_policy.rs.md) (SHA-256 `4966822d375e7ea1b062c5a9d6e229c295130049323b6698bf0a33ab4ea0b5ab`).
- [`absorption_costing_request.rs.md`](absorption/absorption_costing_request.rs.md) (SHA-256 `76a030056183f12b81a4921258bf2dd451cac8be28d5023f2b45632402b1df3a`).
- [`absorption_costing_result.rs.md`](absorption/absorption_costing_result.rs.md) (SHA-256 `035df080b8fa1e76b65069883366fadaf34238d136f3bc022fb02b5a805201cf`).
- [`product_cost_record.rs.md`](absorption/product_cost_record.rs.md) (SHA-256 `3902c036a1b3dce533d2334d3f93604ff01c2f022fb7400896c1efc799e45654`).
- [`product_cost_registry.rs.md`](absorption/product_cost_registry.rs.md) (SHA-256 `5e2b8d486e60ea0532f54247642363afdd2a55a87cd2e05dfcadeab55d800e18`).
- [`fixed_production_overhead.rs.md`](absorption/fixed_production_overhead.rs.md) (SHA-256 `5cca0d1f13b0d5777771fc75ea53bb582d6b9e8899d05af02cc446d8b2110332`).
- [`variable_production_overhead.rs.md`](absorption/variable_production_overhead.rs.md) (SHA-256 `7cf0b910a688048b49636e9bdc73699b9f06d8b6311b7c60872687d1e791e274`).
- [`normal_capacity_reference.rs.md`](absorption/normal_capacity_reference.rs.md) (SHA-256 `972afe91d5ab14a0de7c78bd0c5a19ae890776961eafca94b6f9c48a11372598`).
- [`absorption_cost_snapshot.rs.md`](absorption/absorption_cost_snapshot.rs.md) (SHA-256 `6828f60df366254f28d017b14efc427c23f13815e00500fde2c00a7b30256db4`).
- [`inventory_cost_candidate.rs.md`](absorption/inventory_cost_candidate.rs.md) (SHA-256 `4276a3735da7b11aaee5b0622f23b50aab3ace3e3840734e7b50d2fa2f769f57`).
- [`absorption_reconciliation.rs.md`](absorption/absorption_reconciliation.rs.md) (SHA-256 `4267fdb751b6335044e358e635f9817ed518923a98c67fb9ed916c820740d678`).
- [`historical_product_cost.rs.md`](absorption/historical_product_cost.rs.md) (SHA-256 `1062c7001069a43ba2b8619a8f7d4d2d730fd9bc85922656b8ac28fd42741323`).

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

**Proposed EXT142-FACADE-5162 (NotRun).** Compare the pinned `list_product_costs` declaration at source line 23 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_product_cost_is_recorded_against_the_callers_book`, `the_latest_cost_is_the_first_one_listed_for_the_product`, `stock_value_is_the_unit_cost_times_closing_stock_exactly`, `listing_narrows_to_the_product_and_period_asked_for` No source migration, build, or runtime acceptance was performed.
