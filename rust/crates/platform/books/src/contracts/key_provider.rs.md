# Ownership

This file owns key provider for Books.

Exact owning design pin: [rust/crates/platform/books/BOOKS-DESIGN.md:399](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/books/BOOKS-DESIGN.md#L399).

# Does not own

This file does not own institutional membership, legal ownership, commercial entitlements or financial effects.

# Invariants

Planned module; absent at the pin. BOOKS-DESIGN.md line 399 specifies src/contracts/key_provider.rs.

Required behavior: Keep encryption material reference and access rights separate. Key possession or restored envelope cannot grant writer status.

**File-specific invariant:** The key provider contract references qualified owner evidence and scope without exposing protected material or resolving membership locally; unknown provider yields an unresolved result.

# Integration

```text
qualified Book request or snapshot evidence
   ↓
key provider for Books
   ↓
authorised Book, client or restore coordinator
```

# Scalability

No semantic limit is imposed on qualified Books, memberships or retained history. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, generation cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, Book/organisation identity, evidence type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

BK73-09 (NotRun): Open an archived Book with eligible read access but a revoked former member or writer is named in the package. Expected: History may stage read-only; current authoritative membership and writer fence are never inherited.


---



### Revision 73: Key Provider For Books

**Planned; NotRun.** `src/contracts/key_provider.rs` is absent from `2187ba166dcc`; see [BOOKS-DESIGN.md](../../BOOKS-DESIGN.md), pinned blob `2c6af534924133913138586cb236fee6ab96a9b1`, line 399.

Keep encryption material reference and access rights separate. Key possession or restored envelope cannot grant writer status.

Acceptance: BK73-09 (NotRun): Open an archived Book with eligible read access but a revoked former member or writer is named in the package. Expected: History may stage read-only; current authoritative membership and writer fence are never inherited.

**File-specific proposed acceptance (NotRun):** Hypothetical package references provider policy V1 while returned status is for V2; report edition mismatch and no granted access.

Original acceptance trace: `BK73-09`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-02

Built in `key_provider.rs`. Tested by `holding_a_key_never_makes_a_writer`.
