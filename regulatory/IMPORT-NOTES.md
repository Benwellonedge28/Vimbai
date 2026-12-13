# Regulatory handoff import
Original ZIP SHA-256: `504f82d1365dd7ff2b93ce2cb99f897def2541e5df97c3b48f47104002d39dca`.

The source archive was checked against all 29 listed SHA-256 hashes. All 22 schemas passed Draft 2020-12 metaschema checks; the valid draft and invalid approved authorisation fixtures passed their expected validation outcomes using the source's validation semantics in a temporary, external verification environment.

The 37,567 inventory rows are retained in 4 ordered CSV files under register/. Each part repeats the original header. To reconstruct the exact source bytes, concatenate part 01 in full followed by the remaining parts with their initial header line removed. Reconstruction verified byte-for-byte, source register SHA-256: `6caa83656b63ec2a64f4084ba7dbf79db323122975b72c7d203ea410af1e8445`.

All schemas, fixtures, original design, original verification record and the source checksum ledger are retained. Repository-relative paths are normalized under regulatory/. The source design's inspection baseline is historical; existing regulatory/STRUCTURE.md remains untouched. The source Python validator is not committed because the repository prohibits Python; its validation contract is retained in IMPLEMENTATION-HANDOFF.md. The unmodified source ZIP remains the source of the original utility. The original verification record includes a tooling warmup error unrelated to schema validation; this import does not claim legal approval, implementation completeness, or D4/R5 readiness.
