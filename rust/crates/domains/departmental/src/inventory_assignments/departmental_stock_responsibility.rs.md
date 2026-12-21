# Ownership

This file owns the `departmental stock responsibility` boundary for Departmental `inventory_assignments`. Planned Rust target: `src/inventory_assignments/departmental_stock_responsibility.rs`. Declared by the [Departmental design](../../DEPARTMENTAL-DESIGN.md) at pinned source line 1375; this target is not an existing runtime implementation.

# Does not own

This file does not own external owner records, Book membership, accounting recognition, cash custody or transfer, or Ledger posting. Preserve existing Accounting departmental APIs as compatibility surfaces, not as proof of qualified authority or financial outcome.

# Invariants

Map stewardship by stock, location and interval without granting stock mutation authority. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match.

# Integration

```text
Inventory operations
   ↓
departmental stock responsibility
   ↓
Departmental stock responsibility
```

Resolve owner-qualified inputs before transition. For writes, persist the record and local decision together, and record later independent owner outcomes by original operation ID. Acknowledgement of receipt does not advance an owner-dependent state.

# Scalability

No semantic limit is imposed on valid inventory assignments records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by resource identity, effective interval start, owner receipt ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `stock_ref`, `location_ref`, `quantity`, `unit`, `inventory_receipt`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

Apply [D135-B](../../DEPARTMENTAL-SERVICE-RESOURCE-ACCEPTANCE-135.md#d135-b) (NotRun) at the `departmental_stock_responsibility` boundary. Check conservation on two parallel reservations and verify a release cannot exceed the surviving eligible balance. Assert the invariant above for both allowed and disallowed inputs, including unchanged owner references on rejection.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/departmental/DEPARTMENTAL-DESIGN.md#L1375) declares this planned path. Nothing here asserts implemented behavior. Extend [D135-B](../../DEPARTMENTAL-SERVICE-RESOURCE-ACCEPTANCE-135.md#d135-b) using only scoped synthetic fixtures:

Record responsibility only for six accepted units out of seven dispatched and ten requested. Keep one in transit and three undispatched; no custody transfer or posting from responsibility alone.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
