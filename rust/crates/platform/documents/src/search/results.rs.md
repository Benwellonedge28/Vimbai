<!-- Search / results; planned design only, no implementation claimed. -->

# Ownership

This file owns the `search/results` document contract for the authorized search user. Planned source: `rust/crates/platform/documents/src/search/results.rs`, listed in the [pinned Documents design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md). This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities. No protected effect is executed here.

# Invariants

Return source edition, actual coverage and whether matched text was reviewed or placeholder, without showing restricted metadata. Group qualification: Recheck current permission before hits, excerpts and counts. Metadata is not content verification, publication, or financial evidence; preserve the exact immutable edition.

# Integration

~~~text
allowed query and qualified index snapshot
   ↓
Search / results
   ↓
authorized search user
~~~

# Scalability

No semantic limit is imposed on eligible scoped `search` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry ScopedQuery, Cursor, ActualCoverage, CurrentVisibility with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** DOC101-06: Given: A Book member loses access between search pages. A stale index still has text, highlighted terms and counts. Expected: Reauthorize continuation. Refuse or omit restricted rows, snippets and counts; the old index never restores visibility. Supplemental module check: At src/search/results.rs, use an isolated fixture for this contract: Return source edition, actual coverage and whether matched text was reviewed or placeholder, without showing restricted metadata. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
