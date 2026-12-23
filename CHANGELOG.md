# Changelog

All notable changes are documented here under `[Unreleased]` until release
preparation.

## [Unreleased]

### Changed

- The multi-target prompt header no longer states "ordered most recent
  first"; scopes are described as rendered "in the order the adapter
  requested" (D003). Rendering, structure and identifiers are unchanged, so
  adapters keep their goldens and choose their own ordering policy.


## [0.2.0] - 2026-12-02

### Added

- `NormCompatibility.conformanceSuites` (`#[serde(default)]`): norm-spec
  `0.2.0` lists every shipped suite there while the primary `conformance`
  object stays the frozen A1 identity; handshakes without the field still
  parse (D002).
- Strict `norm-spec/collect/v2` mirrors: `NormCollectV2Response`,
  `NormCollectedScope`, `NormCollectedEntry` (`path` and `digest` always,
  `frontmatter` and `body` only on a full entry).
- `MultiPromptContext::from_batch`: project one batch response into the same
  versioned `MultiPromptContext` the per-target `collect/v1` merge renders —
  request order, full content once, `shared` markers at every reference
  position. Fails closed with `{product}/context/protocol` on the wrong
  `apiVersion` and `{product}/context/reference` on a dangling reference.
  Equivalence with `from_collections` is locked for both adapter identities.

## [0.1.0] - 2026-10-24

### Added

- Family SDK extracted from dsh-norm-spec `0.2.1` per pi-norm-spec D018
  (mirrored as D001): norm-spec protocol mirrors, single-target prompt
  context, multi-target prompt context, and layout index, parameterized by
  `AdapterIdentity`.
- Cross-identity golden fixtures locking byte-for-byte output parity with
  both adapters' current implementations.
- Public repository governance: `main-integrity`, `main-quality`,
  `main-review`, and `release-tag-immutable` rulesets; organization-team
  access; signed linear history.
