# Ownership

This file owns transaction trace interface composition within Ledger Services’ transaction trace boundary. Planned source: `rust/crates/kernel/ledger-services/src/transaction_trace/mod.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin.

Exact owning design pin: [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md:707](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md#L707).

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Expose trace query and traversal only; no authority to mutate, correct or settle a linked record.

Cross-module requirement: preserve typed provenance and limit coverage without disclosing restricted counterparties.

**File-specific invariant:** Trace catalogue retains typed source, linked operation, scope-admitted reference and coverage metadata without reading other Books or correcting transactions. Exact owning direct interfaces: request.rs, transaction_reference.rs, source_reference.rs, journal_reference.rs, trace_reader.rs, trace_graph.rs, financial_effects.rs, source_documents.rs, approval_references.rs, related_transactions.rs, correction_links.rs, settlement_links.rs, lifecycle_links.rs, integrity_links.rs, cross_book_references.rs, completeness.rs, verification.rs. Direct owner-local child contracts: `approval_references.rs.md`, `completeness.rs.md`, `correction_links.rs.md`, `cross_book_references.rs.md`, `financial_effects.rs.md`, `integrity_links.rs.md`, `journal_reference.rs.md`, `lifecycle_links.rs.md`, `related_transactions.rs.md`, `request.rs.md`, `settlement_links.rs.md`, `source_documents.rs.md`, `source_reference.rs.md`, `trace_graph.rs.md`, `trace_reader.rs.md`, `transaction_reference.rs.md`, `verification.rs.md`.

# Integration

```text
authorized source owners and Ledger Core receipts
   ↓
rust/crates/kernel/ledger-services/src/transaction_trace/mod.rs
   ↓
authorized trace reader
```

Carry typed context and output provenance through existing owner ports: TraceScope, TypedNodeId, LinkProof, Coverage, ReadCut. These names describe logical roles, not available Rust symbols.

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

LS95-03 (NotRun), in the owning [Ledger Services design](../../LEDGER-SERVICES-DESIGN.md). Exercise a qualifying result and then alter the exact input implicated by this rule. Assert the grade, evidence reference and preserved prior edition rather than only checking success.

**File-specific proposed acceptance (NotRun):** Two synthetic trace views show limited versus full coverage; both preserve local original ID and do not expose restricted peer records or post.

Original acceptance trace: `LS95-03`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-01

Built in `mod.rs`. The ledger kernel's own types are reused rather than made again.
