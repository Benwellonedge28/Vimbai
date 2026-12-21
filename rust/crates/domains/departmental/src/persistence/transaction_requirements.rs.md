# Ownership

This file owns the `transaction requirements` boundary for Departmental `persistence`. Planned Rust target: `src/persistence/transaction_requirements.rs`. Declared by the [Departmental design](../../DEPARTMENTAL-DESIGN.md) at pinned source line 2761; this target is not an existing runtime implementation.

# Does not own

This file does not own external owner records, Book membership, accounting recognition, cash custody or transfer, or Ledger posting. Preserve existing Accounting departmental APIs as compatibility surfaces, not as proof of qualified authority or financial outcome.

# Invariants

Atomically persist Departmental effects and outcome references; no distributed all-or-nothing claim across owners. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match.

# Integration

```text
Authorized Departmental commands
   ↓
transaction requirements
   ↓
Departmental durable application and reconciliation
```

Resolve owner-qualified inputs before transition. For writes, persist the record and local decision together, and record later independent owner outcomes by original operation ID. Acknowledgement of receipt does not advance an owner-dependent state.

# Scalability

No semantic limit is imposed on valid persistence records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by aggregate revision or owner commit sequence, then operation ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `scope_id`, `operation_id`, `aggregate_id`, `revision`, `commit_receipt`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

Apply [D135-G](../../DEPARTMENTAL-SERVICE-RESOURCE-ACCEPTANCE-135.md#d135-g) (NotRun) at the `transaction_requirements` boundary. Inject interruption after local persistence but before an external reply; recover using original identity with no duplicate local effect. Assert the invariant above for both allowed and disallowed inputs, including unchanged owner references on rejection.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/departmental/DEPARTMENTAL-DESIGN.md#L2761) declares this planned path. Nothing here asserts implemented behavior. Extend [D135-G](../../DEPARTMENTAL-SERVICE-RESOURCE-ACCEPTANCE-135.md#d135-g) using only scoped synthetic fixtures:

Lose reply after local entity and operation record commit. Replay identical scoped intent returns the original ID; a conflicting intent leaves both unchanged and proves no downstream commit.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
