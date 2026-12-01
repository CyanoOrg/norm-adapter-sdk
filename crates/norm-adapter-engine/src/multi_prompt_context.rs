//! Deterministic multi-scope prompt context over normalized norm-spec output.

use std::{collections::HashSet, fmt};

use serde::Serialize;

use crate::{AdapterIdentity, NORM_COLLECT_V2_API, NormCollectResponse, NormCollectV2Response};

/// Maximum UTF-8 size of one rendered multi-target prompt.
pub const MAX_MULTI_PROMPT_BYTES: usize = 256 * 1024;

/// Stable failure while constructing the merged prompt context.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MultiPromptContextError {
    code: String,
    message: String,
}

impl MultiPromptContextError {
    /// Stable machine-readable error code.
    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    /// Human-readable diagnostic.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for MultiPromptContextError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for MultiPromptContextError {}

/// One convention inside a scope: full content on first appearance, a
/// shared marker in every later scope that also collects it (dsh-norm-spec
/// D016 semantics; norm-spec D020 names it a reference).
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MultiScopeConvention {
    /// Root-relative portable path.
    pub path: String,
    /// Parsed YAML frontmatter as JSON data, absent for shared markers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frontmatter: Option<serde_json::Value>,
    /// Trimmed Markdown body, absent for shared markers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// Set when the content was already rendered in an earlier scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shared: Option<bool>,
}

/// One requested scope: the target and its convention list.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MultiScopeContext {
    /// Root-relative target echoed from the collection.
    pub target: String,
    /// Convention paths most-specific-first (including shared markers).
    pub convention_paths: Vec<String>,
    /// Conventions with full content once per path across the request.
    pub conventions: Vec<MultiScopeConvention>,
}

/// Versioned merged prompt context across a bounded set of targets.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MultiPromptContext {
    /// Multi prompt-context protocol identifier.
    #[serde(rename = "apiVersion")]
    pub api_version: &'static str,
    /// Root marker used by upstream portable paths.
    pub root: String,
    /// One scope per requested collection, in request order.
    pub scopes: Vec<MultiScopeContext>,
    /// Complete deterministic prompt, or `None` when every scope is empty.
    pub prompt: Option<String>,
}

/// One scope's chain before rendering: `None` marks a shared marker.
struct PlannedEntry {
    path: String,
    content: Option<(serde_json::Value, String)>,
}

struct PlannedScope {
    target: String,
    entries: Vec<PlannedEntry>,
}

impl PlannedScope {
    fn into_context(self) -> MultiScopeContext {
        let convention_paths = self
            .entries
            .iter()
            .map(|entry| entry.path.clone())
            .collect();
        let conventions = self
            .entries
            .into_iter()
            .map(|entry| match entry.content {
                Some((frontmatter, body)) => MultiScopeConvention {
                    path: entry.path,
                    frontmatter: Some(frontmatter),
                    body: Some(body),
                    shared: None,
                },
                None => MultiScopeConvention {
                    path: entry.path,
                    frontmatter: None,
                    body: None,
                    shared: Some(true),
                },
            })
            .collect();
        MultiScopeContext {
            target: self.target,
            convention_paths,
            conventions,
        }
    }
}

/// The one merge rule both inputs share: a path renders in full the first
/// time it is seen, in request order, and as a shared marker afterwards.
struct MergeState {
    seen: HashSet<String>,
}

impl MergeState {
    fn new() -> Self {
        Self {
            seen: HashSet::new(),
        }
    }

    fn full(&mut self, path: &str, content: Option<(serde_json::Value, String)>) -> PlannedEntry {
        let is_first = self.seen.insert(path.to_owned());
        PlannedEntry {
            path: path.to_owned(),
            content: if is_first { content } else { None },
        }
    }

    fn reference(&self, path: &str) -> Result<PlannedEntry, &'static str> {
        if self.seen.contains(path) {
            Ok(PlannedEntry {
                path: path.to_owned(),
                content: None,
            })
        } else {
            Err("reference entry names a path no earlier scope rendered in full")
        }
    }
}

impl MultiPromptContext {
    /// Merge the `collect/v1` collections of a bounded target set, in request
    /// order.
    ///
    /// # Errors
    ///
    /// Returns a stable error if deterministic JSON serialization fails or
    /// the complete prompt would exceed `MAX_MULTI_PROMPT_BYTES`. Content
    /// is never truncated.
    pub fn from_collections(
        identity: &AdapterIdentity,
        root: impl Into<String>,
        collections: &[NormCollectResponse],
    ) -> Result<Self, MultiPromptContextError> {
        let mut merge = MergeState::new();
        let scopes = collections
            .iter()
            .map(|collection| {
                let entries = collection
                    .norms
                    .iter()
                    .map(|convention| {
                        merge.full(
                            &convention.path,
                            Some((convention.frontmatter.clone(), convention.body.clone())),
                        )
                    })
                    .collect();
                PlannedScope {
                    target: collection.target.clone(),
                    entries,
                }
            })
            .collect();
        Self::render(identity, root, scopes)
    }

    /// Project one `collect/v2` batch response, in request order.
    ///
    /// The result is the same `MultiPromptContext` `from_collections` renders
    /// for the equivalent per-target `collect/v1` responses: full content
    /// once, `shared` markers at every reference position. Digests are not
    /// projected.
    ///
    /// # Errors
    ///
    /// Returns `{product}/context/protocol` when `apiVersion` is not
    /// `norm-spec/collect/v2`, `{product}/context/reference` when a reference
    /// entry names a path no earlier scope rendered in full, and the
    /// serialization or size errors of `from_collections`.
    pub fn from_batch(
        identity: &AdapterIdentity,
        root: impl Into<String>,
        response: &NormCollectV2Response,
    ) -> Result<Self, MultiPromptContextError> {
        if response.api_version != NORM_COLLECT_V2_API {
            return Err(MultiPromptContextError {
                code: format!("{}/context/protocol", identity.product),
                message: format!(
                    "batch collect response is {}; expected {NORM_COLLECT_V2_API}",
                    response.api_version
                ),
            });
        }
        let mut merge = MergeState::new();
        let mut scopes = Vec::with_capacity(response.scopes.len());
        for scope in &response.scopes {
            let mut entries = Vec::with_capacity(scope.norms.len());
            for entry in &scope.norms {
                let planned = if entry.is_reference() {
                    merge
                        .reference(&entry.path)
                        .map_err(|reason| MultiPromptContextError {
                            code: format!("{}/context/reference", identity.product),
                            message: format!("scope {} {reason}: {}", scope.target, entry.path),
                        })?
                } else {
                    merge.full(
                        &entry.path,
                        entry.frontmatter.clone().zip(entry.body.clone()),
                    )
                };
                entries.push(planned);
            }
            scopes.push(PlannedScope {
                target: scope.target.clone(),
                entries,
            });
        }
        Self::render(identity, root, scopes)
    }

    fn render(
        identity: &AdapterIdentity,
        root: impl Into<String>,
        planned: Vec<PlannedScope>,
    ) -> Result<Self, MultiPromptContextError> {
        let scopes: Vec<MultiScopeContext> = planned
            .into_iter()
            .map(PlannedScope::into_context)
            .collect();
        if scopes.iter().all(|scope| scope.conventions.is_empty()) {
            return Ok(Self {
                api_version: identity.prompt_context_multi_api,
                root: root.into(),
                scopes,
                prompt: None,
            });
        }

        let mut sections = Vec::with_capacity(scopes.len());
        for (index, scope) in scopes.iter().enumerate() {
            if scope.conventions.is_empty() {
                continue;
            }
            let projection = serde_json::to_string(&ScopeProjectionView {
                target: &scope.target,
                conventions: &scope.conventions,
            })
            .map_err(|error| MultiPromptContextError {
                code: format!("{}/context/serialization", identity.product),
                message: format!("multi prompt context could not be serialized: {error}"),
            })?;
            sections.push(format!(
                "scope {}/{} target={}:\n{projection}",
                index + 1,
                scopes.len(),
                scope.target
            ));
        }
        let prompt = format!(
            "{}{}\n{}",
            identity.context_multi_header(),
            sections.join("\n"),
            identity.context_multi_footer()
        );
        if prompt.len() > MAX_MULTI_PROMPT_BYTES {
            return Err(MultiPromptContextError {
                code: format!("{}/context/too-large", identity.product),
                message: format!(
                    "multi prompt context is {} bytes; maximum is {MAX_MULTI_PROMPT_BYTES} bytes",
                    prompt.len()
                ),
            });
        }

        Ok(Self {
            api_version: identity.prompt_context_multi_api,
            root: root.into(),
            scopes,
            prompt: Some(prompt),
        })
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ScopeProjectionView<'a> {
    target: &'a str,
    conventions: &'a [MultiScopeConvention],
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{MAX_MULTI_PROMPT_BYTES, MultiPromptContext};
    use crate::{
        AdapterIdentity, NormCollectResponse, NormCollectV2Response, NormCollectedConvention,
        NormCollectedEntry, NormCollectedScope,
    };

    /// Golden identity: preserves the exact dsh-norm-spec 0.2.1 output this
    /// module was extracted from.
    const DSH: AdapterIdentity = AdapterIdentity {
        product: "dsh-norm-spec",
        prompt_context_api: "dsh-norm-spec/prompt-context/v1",
        prompt_context_multi_api: "dsh-norm-spec/prompt-context-multi/v1",
        layout_index_api: "dsh-norm-spec/layout-index/v1",
        context_marker: "DSH_NORM_SPEC_CONTEXT_V1",
        context_multi_marker: "DSH_NORM_SPEC_CONTEXT_MULTI_V1",
        layout_index_marker: "DSH_NORM_LAYOUT_INDEX_V1",
    };

    fn collection(target: &str, norms: &[(&str, &str)]) -> NormCollectResponse {
        NormCollectResponse {
            api_version: "norm-spec/collect/v1".to_owned(),
            root: ".".to_owned(),
            target: target.to_owned(),
            norms: norms
                .iter()
                .map(|(path, body)| NormCollectedConvention {
                    path: (*path).to_owned(),
                    frontmatter: json!({"metadata": {"layer": "demo"}}),
                    body: (*body).to_owned(),
                })
                .collect(),
        }
    }

    #[test]
    fn scopes_stay_in_request_order_and_share_content_once() {
        let collections = vec![
            collection(
                "docs",
                &[("docs/.norm", "docs body"), (".norm", "root body")],
            ),
            collection(
                "crates",
                &[("crates/.norm", "crates body"), (".norm", "root body")],
            ),
            collection(".", &[(".norm", "root body")]),
        ];
        let context = MultiPromptContext::from_collections(&DSH, ".", &collections)
            .unwrap_or_else(|error| panic!("merge: {error}"));
        assert_eq!(context.api_version, "dsh-norm-spec/prompt-context-multi/v1");
        assert_eq!(context.scopes.len(), 3);
        assert_eq!(context.scopes[0].target, "docs");
        assert_eq!(context.scopes[2].conventions.len(), 1);
        assert_eq!(context.scopes[2].conventions[0].shared, Some(true));
        assert!(context.scopes[1].conventions[1].shared.unwrap_or(false));
        let prompt = context
            .prompt
            .as_deref()
            .unwrap_or_else(|| panic!("non-empty merge renders"));
        assert!(prompt.starts_with("DSH_NORM_SPEC_CONTEXT_MULTI_V1\n"));
        assert!(prompt.ends_with("\nEND_DSH_NORM_SPEC_CONTEXT_MULTI_V1"));
        assert!(prompt.contains("scope 1/3 target=docs:"));
        assert!(prompt.contains("docs body"));
        assert!(prompt.contains("\"crates/.norm\""));
        assert_eq!(
            prompt.matches("root body").count(),
            1,
            "root body renders once"
        );
    }

    #[test]
    fn all_empty_scopes_yield_a_typed_null_prompt() {
        let context = MultiPromptContext::from_collections(&DSH, ".", &[collection("docs", &[])])
            .unwrap_or_else(|error| panic!("empty merge: {error}"));
        assert!(context.scopes[0].conventions.is_empty());
        assert!(context.prompt.is_none());
    }

    #[test]
    fn empty_scopes_are_skipped_between_rendered_sections() {
        let collections = vec![
            collection("docs", &[("docs/.norm", "docs body")]),
            collection(".", &[]),
        ];
        let context = MultiPromptContext::from_collections(&DSH, ".", &collections)
            .unwrap_or_else(|error| panic!("one scope renders: {error}"));
        let prompt = context
            .prompt
            .as_deref()
            .unwrap_or_else(|| panic!("one scope renders"));
        assert!(prompt.contains("scope 1/2 target=docs:"));
        assert!(!prompt.contains("target=.:"));
    }

    #[test]
    fn oversized_merge_fails_instead_of_truncating() {
        let huge = "x".repeat(MAX_MULTI_PROMPT_BYTES);
        let collections = vec![collection("docs", &[("docs/.norm", &huge)])];
        let Err(error) = MultiPromptContext::from_collections(&DSH, ".", &collections) else {
            panic!("oversized merge must fail");
        };
        assert_eq!(error.code(), "dsh-norm-spec/context/too-large");
    }

    #[test]
    fn rendering_is_deterministic() {
        let collections = vec![
            collection(
                "docs",
                &[("docs/.norm", "docs body"), (".norm", "root body")],
            ),
            collection(
                "crates",
                &[("crates/.norm", "crates body"), (".norm", "root body")],
            ),
        ];
        let first = MultiPromptContext::from_collections(&DSH, ".", &collections)
            .unwrap_or_else(|error| panic!("first: {error}"));
        let second = MultiPromptContext::from_collections(&DSH, ".", &collections)
            .unwrap_or_else(|error| panic!("second: {error}"));
        assert_eq!(first, second);
    }

    type BatchNorm<'a> = (&'a str, &'a str, bool);

    fn batch(scopes: &[(&str, &[BatchNorm])]) -> NormCollectV2Response {
        NormCollectV2Response {
            api_version: "norm-spec/collect/v2".to_owned(),
            root: ".".to_owned(),
            scopes: scopes
                .iter()
                .map(|(target, norms)| NormCollectedScope {
                    target: (*target).to_owned(),
                    norms: norms
                        .iter()
                        .map(|(path, body, full)| NormCollectedEntry {
                            path: (*path).to_owned(),
                            digest: format!("sha256:{}", "0".repeat(64)),
                            frontmatter: (*full).then(|| json!({"metadata": {"layer": "demo"}})),
                            body: (*full).then(|| (*body).to_owned()),
                        })
                        .collect(),
                })
                .collect(),
        }
    }

    #[test]
    fn batch_projection_equals_the_v1_merge_byte_for_byte() {
        let collections = vec![
            collection(
                "docs",
                &[("docs/.norm", "docs body"), (".norm", "root body")],
            ),
            collection(
                "crates",
                &[("crates/.norm", "crates body"), (".norm", "root body")],
            ),
            collection(".", &[(".norm", "root body")]),
        ];
        let response = batch(&[
            (
                "docs",
                &[
                    ("docs/.norm", "docs body", true),
                    (".norm", "root body", true),
                ],
            ),
            (
                "crates",
                &[("crates/.norm", "crates body", true), (".norm", "", false)],
            ),
            (".", &[(".norm", "", false)]),
        ]);
        for identity in [&DSH, &super::tests_identity::PI] {
            let merged = MultiPromptContext::from_collections(identity, ".", &collections)
                .unwrap_or_else(|error| panic!("merge: {error}"));
            let projected = MultiPromptContext::from_batch(identity, ".", &response)
                .unwrap_or_else(|error| panic!("batch: {error}"));
            assert_eq!(
                projected, merged,
                "identities must agree for {}",
                identity.product
            );
            assert_eq!(projected.prompt, merged.prompt);
        }
    }

    #[test]
    fn empty_batch_scopes_stay_empty_and_all_empty_renders_nothing() {
        let response = batch(&[("docs", &[]), (".", &[])]);
        let context = MultiPromptContext::from_batch(&DSH, ".", &response)
            .unwrap_or_else(|error| panic!("empty batch: {error}"));
        assert_eq!(context.scopes.len(), 2);
        assert!(
            context
                .scopes
                .iter()
                .all(|scope| scope.conventions.is_empty())
        );
        assert!(context.prompt.is_none());
    }

    #[test]
    fn batch_rejects_the_wrong_protocol_and_dangling_references() {
        let mut wrong = batch(&[("docs", &[(".norm", "root", true)])]);
        wrong.api_version = "norm-spec/collect/v1".to_owned();
        let Err(error) = MultiPromptContext::from_batch(&DSH, ".", &wrong) else {
            panic!("wrong protocol must fail");
        };
        assert_eq!(error.code(), "dsh-norm-spec/context/protocol");

        let dangling = batch(&[("docs", &[(".norm", "", false)])]);
        let Err(error) = MultiPromptContext::from_batch(&DSH, ".", &dangling) else {
            panic!("dangling reference must fail");
        };
        assert_eq!(error.code(), "dsh-norm-spec/context/reference");
    }
}

#[cfg(test)]
mod tests_identity {
    use crate::AdapterIdentity;

    /// Golden identity for the second adapter, used by the equivalence test.
    pub(super) const PI: AdapterIdentity = AdapterIdentity {
        product: "pi-norm-spec",
        prompt_context_api: "pi-norm-spec/prompt-context/v1",
        prompt_context_multi_api: "pi-norm-spec/prompt-context-multi/v1",
        layout_index_api: "pi-norm-spec/layout-index/v1",
        context_marker: "PI_NORM_SPEC_CONTEXT_V1",
        context_multi_marker: "PI_NORM_SPEC_CONTEXT_MULTI_V1",
        layout_index_marker: "PI_NORM_LAYOUT_INDEX_V1",
    };
}
