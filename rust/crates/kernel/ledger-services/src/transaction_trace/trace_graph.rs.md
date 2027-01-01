<!-- Trace Graph; planned design only, no implementation claimed. -->

# Ownership

This file owns trace graph within Ledger Services’ transaction trace boundary. Planned source: `rust/crates/kernel/ledger-services/src/transaction_trace/trace_graph.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin. The pinned owner design declares `src/transaction_trace/trace_graph.rs` at line 713.

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Store stable node IDs and typed directed edges, deduplicate visited nodes, and return bounded continuation for cycles or truncation. Cross-module requirement: preserve typed provenance and limit coverage without disclosing restricted counterparties.

# Integration

~~~text
authorized source owners and Ledger Core receipts
   ↓
Trace Graph
   ↓
authorized trace reader
~~~

# Scalability

No semantic limit is imposed on eligible scoped transaction trace records by this module. Use scoped pagination with explicit budgets and continuation; report partial work when exhausted instead of altering results.

# Determinism

Replay under the same authorized selection, immutable input editions and policy revision must yield the same qualification and identifiers. Use stable scoped keys and ordered outputs; no wall-clock defaults or implicit tie-breaking.

# Resource safety

Use Safe Rust; bound the frontier and resume from a scoped cursor with visited-node tracking. Do not hold write locks across owner calls. Clear transient work on cancellation and do not commit a success status for incomplete work.

# Errors

Use typed outcomes for UnavailableEdge, StaleCut, LimitedScope. Preserve retry against the original operation/cursor where valid; distinguish denial from absent evidence without leaking restricted identity.

# Serialization

Carry schema version and scoped stable IDs with TraceScope, TypedNodeId, LinkProof, Coverage, ReadCut. Encode exact Money via Common with currency and basis; distinguish absent, observed zero and withheld. Unknown grades cannot become qualified on decode.

# Testing

**Proposed; NotRun.** Given: An authorized A-side trace has a linked B-side Book outside the reader's permissions. An external settlement observation exists but no authoritative application receipt. Expected: Return a limited A-side trace without disclosing the B-side identifier. Do not display the source observation as applied settlement or ledger posting proof. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.

## As built, 2027-01-01

Built in `trace_graph.rs`. Tested by `a_loop_is_visited_once_and_a_short_budget_says_what_it_left`, `links_of_a_kind_not_asked_for_are_not_followed`. The ledger kernel's own types are reused rather than made again.
