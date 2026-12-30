use crate::models::{
    MyPullRequest, PipelineStatus, Provider, RemoteRepoSummary, RepoConfig, RepoMetrics,
};
use crate::providers::{default_display_name, sort_my_prs};
use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;
use std::collections::HashSet;

const GITHUB_GRAPHQL_URL: &str = "https://api.github.com/graphql";
const GITHUB_REST_URL: &str = "https://api.github.com";

#[derive(Deserialize)]
struct GraphQlResponse<T> {
    data: Option<T>,
    errors: Option<Vec<GraphQlError>>,
}

#[derive(Deserialize)]
struct GraphQlError {
    message: String,
}

async fn run_graphql<T: for<'de> Deserialize<'de>>(
    client: &Client,
    token: &str,
    query: &str,
    variables: serde_json::Value,
) -> Result<T, String> {
    let resp = client
        .post(GITHUB_GRAPHQL_URL)
        .bearer_auth(token)
        .json(&json!({ "query": query, "variables": variables }))
        .send()
        .await
        .map_err(|e| format!("Erro de rede no GitHub: {e}"))?;

    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("HTTP {status} no GitHub: {body}"));
    }

    let parsed: GraphQlResponse<T> = resp
        .json()
        .await
        .map_err(|e| format!("Resposta inválida do GitHub: {e}"))?;

    if let Some(errors) = parsed.errors {
        if !errors.is_empty() {
            let msg = errors
                .into_iter()
                .map(|e| {
                    if e.message.contains("Could not resolve to a Repository") {
                        format!(
                            "{} (Verifique se o nome está correto e se o token tem permissão 'repo' / acesso à organização ou SSO autorizado.)",
                            e.message
                        )
                    } else {
                        e.message
                    }
                })
                .collect::<Vec<_>>()
                .join("; ");
            return Err(msg);
        }
    }

    parsed
        .data
        .ok_or_else(|| "Resposta vazia da API GraphQL do GitHub".to_string())
}

#[derive(Deserialize)]
struct ViewerData {
    viewer: ViewerLogin,
}

#[derive(Deserialize)]
struct ViewerLogin {
    login: String,
}

pub async fn fetch_username(client: &Client, token: &str) -> Result<String, String> {
    let data: ViewerData =
        run_graphql(client, token, "query { viewer { login } }", json!({})).await?;
    Ok(data.viewer.login)
}

#[derive(Deserialize)]
struct RepoPrsData {
    repository: Option<GhRepository>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GhRepository {
    name_with_owner: String,
    url: String,
    pull_requests: GhPullRequestConnection,
}

#[derive(Deserialize)]
struct GhPullRequestConnection {
    nodes: Vec<GhPullRequest>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GhPullRequest {
    number: u64,
    title: String,
    url: String,
    is_draft: bool,
    updated_at: String,
    author: Option<GhActor>,
    review_decision: Option<String>,
    review_requests: GhCountOnly,
    reviews: GhReviewConnection,
    commits: GhCommitConnection,
}

#[derive(Deserialize)]
struct GhActor {
    login: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GhCountOnly {
    total_count: usize,
}

#[derive(Deserialize)]
struct GhReviewConnection {
    nodes: Vec<GhReview>,
}

#[derive(Deserialize)]
struct GhReview {
    author: Option<GhActor>,
    state: String,
}

#[derive(Deserialize)]
struct GhCommitConnection {
    nodes: Vec<GhCommitNode>,
}

#[derive(Deserialize)]
struct GhCommitNode {
    commit: GhCommit,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GhCommit {
    status_check_rollup: Option<GhStatusRollup>,
}

#[derive(Deserialize)]
struct GhStatusRollup {
    state: String,
}

pub async fn fetch_repo_metrics(
    client: &Client,
    token: &str,
    repo_cfg: &RepoConfig,
    current_user: Option<&str>,
) -> Result<RepoMetrics, String> {
    let trimmed = repo_cfg.full_name.trim().trim_matches('/');
    let (owner, name) = trimmed
        .split_once('/')
        .ok_or_else(|| format!("Formato inválido '{trimmed}'. Use 'owner/repo'."))?;

    const QUERY: &str = r#"
        query($owner: String!, $name: String!) {
            repository(owner: $owner, name: $name) {
                nameWithOwner
                url
                pullRequests(states: OPEN, first: 100, orderBy: { field: UPDATED_AT, direction: DESC }) {
                    nodes {
                        number
                        title
                        url
                        isDraft
                        updatedAt
                        author { login }
                        reviewDecision
                        reviewRequests(first: 20) { totalCount }
                        reviews(first: 30) {
                            nodes {
                                author { login }
                                state
                            }
                        }
                        commits(last: 1) {
                            nodes {
                                commit {
                                    statusCheckRollup {
                                        state
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    "#;

    let data: RepoPrsData = run_graphql(
        client,
        token,
        QUERY,
        json!({ "owner": owner, "name": name }),
    )
    .await?;

    let repo = data
        .repository
        .ok_or_else(|| format!("Repositório '{trimmed}' não encontrado ou sem permissão."))?;

    let total_open = repo.pull_requests.nodes.len();
    let mut mine_open = 0usize;
    let mut others_without_reviewer = 0usize;
    let mut my_prs = Vec::new();

    for pr in repo.pull_requests.nodes {
        let author_login = pr.author.as_ref().map(|a| a.login.as_str()).unwrap_or("");
        let is_mine = current_user
            .map(|u| author_login.eq_ignore_ascii_case(u))
            .unwrap_or(false);

        let non_author_reviews: Vec<&GhReview> = pr
            .reviews
            .nodes
            .iter()
            .filter(|rev| {
                rev.author
                    .as_ref()
                    .map(|a| !a.login.eq_ignore_ascii_case(author_login))
                    .unwrap_or(true)
            })
            .collect();

        if is_mine {
            mine_open += 1;

            let rollup_state = pr
                .commits
                .nodes
                .first()
                .and_then(|n| n.commit.status_check_rollup.as_ref())
                .map(|r| r.state.as_str());

            let pipeline_status = match rollup_state {
                Some("FAILURE" | "ERROR") => PipelineStatus::Failed,
                Some("PENDING" | "EXPECTED") => PipelineStatus::Running,
                Some("SUCCESS") => PipelineStatus::Success,
                _ => PipelineStatus::None,
            };

            let approved_by_decision = pr.review_decision.as_deref() == Some("APPROVED");
            let changes_requested_by_decision =
                pr.review_decision.as_deref() == Some("CHANGES_REQUESTED");

            let has_approval_review = non_author_reviews.iter().any(|r| r.state == "APPROVED");
            let has_changes_requested = changes_requested_by_decision
                || non_author_reviews
                    .iter()
                    .any(|r| r.state == "CHANGES_REQUESTED");

            let pending_review = !approved_by_decision && !has_approval_review;

            my_prs.push(MyPullRequest {
                number: pr.number,
                title: pr.title,
                url: pr.url,
                draft: pr.is_draft,
                pipeline_status,
                pending_review,
                changes_requested: has_changes_requested,
                updated_at: pr.updated_at,
            });
        } else if !pr.is_draft
            && pr.review_requests.total_count == 0
            && non_author_reviews.is_empty()
        {
            others_without_reviewer += 1;
        }
    }

    sort_my_prs(&mut my_prs);

    Ok(RepoMetrics {
        provider: Provider::Github,
        full_name: repo.name_with_owner,
        display_name: default_display_name(repo_cfg),
        repo_url: repo.url,
        total_open,
        mine_open,
        others_without_reviewer,
        my_prs,
        error: None,
    })
}

#[derive(Deserialize)]
struct MergedSearchData {
    search: MergedSearchConnection,
}

#[derive(Deserialize)]
struct MergedSearchConnection {
    nodes: Vec<MergedSearchNode>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MergedSearchNode {
    merged_at: Option<String>,
    repository: Option<MergedRepoRef>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MergedRepoRef {
    name_with_owner: String,
}

pub async fn fetch_merged_timestamps(
    client: &Client,
    token: &str,
    since: DateTime<Utc>,
    allowed_repos: Option<&HashSet<String>>,
) -> Result<Vec<DateTime<Utc>>, String> {
    let since_str = since.format("%Y-%m-%dT%H:%M:%SZ");
    let search_query = format!("is:pr is:merged author:@me merged:>={since_str}");

    const QUERY: &str = r#"
        query($q: String!) {
            search(query: $q, type: ISSUE, first: 100) {
                nodes {
                    ... on PullRequest {
                        mergedAt
                        repository {
                            nameWithOwner
                        }
                    }
                }
            }
        }
    "#;

    let data: MergedSearchData =
        run_graphql(client, token, QUERY, json!({ "q": search_query })).await?;

    let mut timestamps = Vec::new();
    for node in data.search.nodes {
        let Some(merged_at_str) = node.merged_at else {
            continue;
        };

        if let Some(allowed) = allowed_repos {
            let repo_name = node
                .repository
                .as_ref()
                .map(|r| r.name_with_owner.to_lowercase())
                .unwrap_or_default();
            if !allowed.contains(&repo_name) {
                continue;
            }
        }

        if let Ok(dt) = DateTime::parse_from_rfc3339(&merged_at_str) {
            timestamps.push(dt.with_timezone(&Utc));
        }
    }

    Ok(timestamps)
}

#[derive(Deserialize)]
struct GhRestRepo {
    full_name: String,
    description: Option<String>,
    private: bool,
}

pub async fn list_repos(
    client: &Client,
    token: &str,
    query: &str,
) -> Result<Vec<RemoteRepoSummary>, String> {
    let url = format!(
        "{GITHUB_REST_URL}/user/repos?sort=updated&direction=desc&per_page=100&affiliation=owner,collaborator,organization_member"
    );

    let resp = client
        .get(url)
        .bearer_auth(token)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Erro ao listar repositórios do GitHub: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("GitHub retornou HTTP {}", resp.status()));
    }

    let repos: Vec<GhRestRepo> = resp
        .json()
        .await
        .map_err(|e| format!("Erro ao ler resposta do GitHub: {e}"))?;

    let q = query.trim().to_lowercase();
    Ok(repos
        .into_iter()
        .filter(|r| q.is_empty() || r.full_name.to_lowercase().contains(&q))
        .take(50)
        .map(|r| RemoteRepoSummary {
            provider: Provider::Github,
            full_name: r.full_name,
            description: r.description,
            private: r.private,
        })
        .collect())
}
