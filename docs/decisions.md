# Decision Records

Decision records are append-only. Reversals are new records referencing the
decision they replace.

## D001 — Mirror pi-norm-spec D018: extract the shared engine, parameterize only identity

**Decision.** This repository hosts the family SDK decided by pi-norm-spec
D018 (2026-10-23). The `norm-adapter-engine` crate owns the host-agnostic
engine-side merge/projection extracted from dsh-norm-spec `0.2.1`: the
norm-spec protocol mirrors (`norm_protocol.rs`), single-target prompt context
(`prompt_context.rs`), multi-target prompt context (`multi_prompt_context.rs`,
dsh-norm-spec D016 semantics), and the layout index (`layout_index.rs`,
dsh-norm-spec D014/D015). Every machine API identifier, error-code prefix,
and prompt marker comes from the adapter-supplied `AdapterIdentity`; nothing
else may vary between hosts. Bridge process protocols, sealed-payload and
distribution verification, upstream pins, host injection idioms, and release
cadences stay in each adapter repository. Adapters pin this crate exactly
(`=x.y.z`); this crate carries an independent SemVer line from `0.1.0`.

**Context.** dsh-norm-spec D001 forked pi-norm-spec's engine at its
E2-complete state under a fork-now-converge-later agreement: the shared Host
Adapter SDK waits for the second adapter. Both adapters are now published
(pi-norm-spec `v0.1.0-beta.1`, 2026-09-05; dsh-norm-spec `0.2.1`, 2026-10-01),
and both sides approved convergence during the norm-spec soak window. The
2026-10-23 audit found the shared modules identical modulo identity strings,
with dsh-norm-spec `0.2.1` additionally carrying the operating multi-target
and layout-index work — so it is the extraction source, cross-checked against
pi-norm-spec's copies.

**Rationale.** Convergence removes the defect class where a fix lands in one
fork only. Parameterizing exactly the identity points documented by
dsh-norm-spec D001 keeps each host's wire output byte-stable, so adoption is
verifiable by golden-output gates rather than review trust. A standalone
repository preserves both adapters' release independence; neither adapter
repo hosting the SDK recreates the asymmetry that decision rejected. The
phase plan and gates live in pi-norm-spec
`docs/planning/wsd-sdk-convergence-plan.md`; this repository's status doc
tracks its own execution.

## D002 — Parse the collect/v2 handshake and project batch collect responses

**Decision.** The SDK moves to `0.2.0` with three additive changes so an
adapter can pin a norm-spec release that carries `collect/v2` (norm-spec
D020/D021):

1. `NormCompatibility` gains `conformanceSuites: Vec<NormConformanceIdentity>`
   (`#[serde(default)]`, `deny_unknown_fields` kept). norm-spec `0.2.0` lists
   every suite it ships there while the primary `conformance` object stays the
   frozen A1 identity; without the field the strict mirror rejects that
   handshake, so no adapter could pin such a release at all. `default` keeps
   handshakes without the field (rc.1 and `0.1.0`) parseable.
2. New strict mirrors `NormCollectV2Response`, `NormCollectedScope`, and
   `NormCollectedEntry` for `norm-spec/collect/v2`: `path` and `digest` on every
   entry, `frontmatter` and `body` only on a full entry.
3. `MultiPromptContext::from_batch(identity, root, &NormCollectV2Response)`
   projects one batch response into the same versioned `MultiPromptContext`
   the adapters already render: request order, most-specific-first chains,
   full content once, `shared` markers at reference positions. It is the
   engine-side merge norm-spec now owns upstream. `from_collections` over N
   `collect/v1` responses stays available, and the two must agree byte for byte
   on the same files; that equivalence is the migration gate, locked for both
   adapter identities. The projection carries no digests, so every existing
   golden stays byte-identical.

Fail-closed additions: `from_batch` rejects a response whose `apiVersion` is
not `norm-spec/collect/v2` (`{product}/context/protocol`) and a reference
entry whose path has no earlier full entry in the same response
(`{product}/context/reference`). Content is never synthesized for a missing
full entry and never truncated above `MAX_MULTI_PROMPT_BYTES`.

**Context.** norm-spec landed `collect/v2` on 2026-11-30 and prepares
`0.2.0-rc.1`. Both adapters compare the whole handshake for equality and parse
it through this crate's `deny_unknown_fields` mirror, so the SDK must ship
before either adapter bumps its upstream pin.

**Rationale.** Keeping the projection output unchanged makes an adapter's
migration one call site — replace the per-target fan-out plus
`from_collections` with `from_batch` — verified by a byte-identical prompt,
with host markers, reminder lifecycle, and injection idioms untouched under
D001. An equivalence gate is stronger than recapturing goldens: it proves the
upstream merge and the SDK merge are the same function on the same input.

## D003 — The multi-target prompt header leaves the scope order to the adapter

**Decision.** The multi-target prompt header no longer states an order. It
reads "…for each scoped directory in the order the adapter requested,
most-specific first within a scope…", and scopes are rendered in request
order as before. Adapters own their ordering statement: dsh-norm-spec orders
targets deterministically (dsh-norm-spec D025) once it pins this release;
an adapter that still requests recency order is described correctly as well.
No field, identifier or structure changes and the projection is otherwise
byte-identical, so this ships as a patch release.

**Context.** The `0.2.0` header said "ordered most recent first" because both
adapters then requested scopes in recency order. dsh-norm-spec D025
(2026-12-23) makes the target order deterministic — depth, then path — and
independent of tool completion order; under that request the sentence would
be false, and its first half-step (an order-insensitive emission gate) already
shipped without it.

**Rationale.** The order of scopes is not an input to any rule and carries no
contract meaning. A header that names one adapter's policy turns every other
policy into a misstatement; leaving the order to the adapter keeps the SDK the
single owner of rendering while the adapter stays the single owner of
selection.
