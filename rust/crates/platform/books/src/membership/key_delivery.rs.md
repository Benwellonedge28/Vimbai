# Ownership

This file owns key delivery for Books.

Exact owning design pin: [rust/crates/platform/books/BOOKS-DESIGN.md:678](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/books/BOOKS-DESIGN.md#L678).

# Does not own

This file does not own institutional membership, legal ownership, commercial entitlements or financial effects.

# Invariants

Planned module; absent at the pin. BOOKS-DESIGN.md line 678 specifies src/membership/key_delivery.rs.

Required behavior: Issue key envelope only via qualified key infrastructure and authorized recipient; cached key does not prove active membership.

**File-specific invariant:** Membership disposition and independently observed delivery result remain distinct and scoped to the same Book; a delivery label does not grant or extend membership.

# Integration

```text
qualified Book request or snapshot evidence
   ↓
key delivery for Books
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



### Revision 73: Key Delivery For Books

**Planned; NotRun.** `src/membership/key_delivery.rs` is absent from `2187ba166dcc`; see [BOOKS-DESIGN.md](../../BOOKS-DESIGN.md), pinned blob `2c6af534924133913138586cb236fee6ab96a9b1`, line 678.

Issue key envelope only via qualified key infrastructure and authorized recipient; cached key does not prove active membership.

Acceptance: BK73-09 (NotRun): Open an archived Book with eligible read access but a revoked former member or writer is named in the package. Expected: History may stage read-only; current authoritative membership and writer fence are never inherited.

**File-specific proposed acceptance (NotRun):** Fictional member label M has historical delivery receipt for Book B@1 but no active membership evidence for B@2; preserve history and report current access unresolved.

Original acceptance trace: `BK73-09`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-02

Built in `key_delivery.rs`. Tested by `keys_go_only_to_authorised_members_through_their_owner`.
