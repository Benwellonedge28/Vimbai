# integrity/merkle: tree commitments

## As built, 2027-01-01

Merkle trees over a Book's commitments, under RFC 6962 with SHA-256. A tree adds to the hash chain and never replaces it.

## The design

Design only and **conditional**: build this only after a Merkle profile is approved. Nothing in ordinary posting needs it. Every
test is **NotRun**. Parent: [integrity](../mod.rs.md).

## Purpose and scope

Let somebody check that one entry belongs to a large history without receiving the whole history. A tree adds to the hash chain
and never replaces it.

## Files

| File | Responsibility | Needs first |
| --- | --- | --- |
| `mod.rs` | Declarations only | none |
| `leaf.rs` | Turn an entry commitment into a leaf digest | `integrity/commitment.rs` |
| `node.rs` | Combine two child digests | `integrity/digest.rs`, `canonicalisation/domain_separation.rs` |
| `root.rs` | A root digest with its tree size, scope and profile version. A root without its size is not accepted | `integrity/digest.rs`, `foundation/versions.rs` |
| `construction.rs` | Build a root from ordered leaves | `leaf.rs`, `node.rs`, `root.rs` |
| `incremental.rs` | Add leaves to a stored edge of the tree. The result must equal a full build | `construction.rs` |
| `verification.rs` | Recompute a root from a leaf and a path | `construction.rs` |

## Recommended profile

Use the tree defined by RFC 6962 with SHA-256, because it is published and has independent implementations to test against:

- leaf digest = SHA-256 of byte `00` followed by the leaf data; here the leaf data is the 32-byte entry commitment;
- node digest = SHA-256 of byte `01`, the left digest, then the right digest;
- a tree of n leaves splits at the largest power of two smaller than n. No leaf is ever duplicated to fill a level.

The two prefixes stop a node being passed off as a leaf. Leaves follow the chain's sequence.

## Limits and errors

Building uses memory that grows with the tree's height, not its size. Errors: `UnsupportedProfile`, `SizeMismatch`,
`MalformedPath`, `BudgetExhausted`. A path longer than the tree's height is rejected before any hashing.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| MRK-01 | No leaves | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| MRK-02 | One leaf with empty data | `6e340b9cffb37a989ca544e6bb780a2c78901d3fb33738768511a30617afa01d` |
| MRK-03 | Every size from 1 to 64, built whole and one leaf at a time | identical roots |
| MRK-04 | Two leaves swapped | different root |
| MRK-05 | Three leaves against four where the last is repeated | different roots |
| MRK-06 | A node digest offered as a leaf | verification fails |
