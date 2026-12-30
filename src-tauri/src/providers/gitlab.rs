use crate::models::{
    MyPullRequest, PipelineStatus, Provider, RemoteRepoSummary, RepoConfig, RepoMetrics,
};
use crate::providers::{default_display_name, sort_my_prs};
use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;
use std::collections::HashSet;

const GITLAB_GRAPHQL_URL: &str = "https://gitlab.com/api/graphql";
const GITLAB_REST_URL: &str = "https://gitlab.com/api/v4";

#[derive(Deserialize)]
struct GlUser {
    username: String,
}

pub async fn fetch_username(client: &Client, token: &str) -> Result<String, String> {
    let resp = client
        .get(format!("{GITLAB_REST_URL}/user"))
        .header("PRIVATE-TOKEN", token)
        .send()
        .await
        .map_err(|e| format!("Erro de rede no GitLab: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!(
            "Falha ao autenticar no GitLab (HTTP {}). Verifique o token.",
            resp.status()
        ));
    }

    let user: GlUser = resp
        .json()
        .await
        .map_err(|e| format!("Resposta inválida do GitLab: {e}"))?;

    Ok(user.username)
}

#[derive(Deserialize)]
struct GlGraphQlResponse<T> {
    data: Option<T>,
    errors: Option<Vec<GlGraphQlError>>,
}

#[derive(Deserialize)]
struct GlGraphQlError {
    message: String,
}

#[derive(Deserialize)]
struct GlProjectData {
    project: Option<GlProject>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GlProject {
    full_path: String,
    web_url: String,
    merge_requests: GlMrConnection,
}

#[derive(Deserialize)]
struct GlMrConnection {
    nodes: Vec<GlMergeRequest>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GlMergeRequest {
    iid: String,
    title: String,
    web_url: String,
    draft: bool,
    updated_at: String,
    author: Option<GlActor>,
    reviewers: Option<GlActorConnection>,
    approved: Option<bool>,
    approved_by: Option<GlActorConnection>,
    head_pipeline: Option<GlPipeline>,
    detailed_merge_status: Option<String>,
}

#[derive(Deserialize)]
struct GlActorConnection {
    nodes: Vec<GlActor>,
}

#[derive(Deserialize)]
struct GlActor {
    username: String,
}

#[derive(Deserialize)]
struct GlPipeline {
    status: String,
}

pub async fn fetch_repo_metrics(
    client: &Client,
    token: &str,
    repo_cfg: &RepoConfig,
    current_user: Option<&str>,
) -> Result<RepoMetrics, String> {
    let full_path = repo_cfg.full_name.trim().trim_matches('/');

    const QUERY: &str = r#"
        query($fullPath: ID!) {
            project(fullPath: $fullPath) {
                fullPath
                webUrl
                mergeRequests(state: opened, first: 100, sort: UPDATED_DESC) {
                    nodes {
                        iid
                        title
                        webUrl
                        draft
                        updatedAt
                        author { username }
                        reviewers { nodes { username } }
                        approved
                        approvedBy { nodes { username } }
                        headPipeline { status }
                        detailedMergeStatus
                    }
                }
            }
        }
    "#;

    let resp = client
        .post(GITLAB_GRAPHQL_URL)
        .header("PRIVATE-TOKEN", token)
        .json(&json!({
            "query": QUERY,
            "variables": { "fullPath": full_path }
        }))
        .send()
        .await
        .map_err(|e| format!("Erro de rede no GitLab: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("GitLab retornou HTTP {}", resp.status()));
    }

    let parsed: GlGraphQlResponse<GlProjectData> = resp
        .json()
        .await
        .map_err(|e| format!("Resposta GraphQL inválida do GitLab: {e}"))?;

    if let Some(errors) = parsed.errors {
        if !errors.is_empty() {
            let msg = errors
                .into_iter()
                .map(|e| e.message)
                .collect::<Vec<_>>()
                .join("; ");
            return Err(msg);
        }
    }

    let project = parsed
        .data
        .and_then(|d| d.project)
        .ok_or_else(|| format!("Projeto GitLab '{full_path}' não encontrado ou sem permissão."))?;

    let total_open = project.merge_requests.nodes.len();
    let mut mine_open = 0usize;
    let mut others_without_reviewer = 0usize;
    let mut my_prs = Vec::new();

    for mr in project.merge_requests.nodes {
        let author_username = mr
            .author
            .as_ref()
            .map(|a| a.username.as_str())
            .unwrap_or("");
        let is_mine = current_user
            .map(|u| author_username.eq_ignore_ascii_case(u))
            .unwrap_or(false);

        let reviewer_count = mr
            .reviewers
            .as_ref()
            .map(|r| r.nodes.len())
            .unwrap_or(0);
        let approver_count = mr
            .approved_by
            .as_ref()
            .map(|a| a.nodes.len())
            .unwrap_or(0);

        if is_mine {
            mine_open += 1;

            let pipeline_status = match mr.head_pipeline.as_ref().map(|p| p.status.as_str()) {
                Some("FAILED" | "CANCELED") => PipelineStatus::Failed,
                Some("RUNNING" | "PENDING" | "PREPARING" | "CREATED" | "WAITING_FOR_RESOURCE") => {
                    PipelineStatus::Running
                }
                Some("SUCCESS") => PipelineStatus::Success,
                _ => PipelineStatus::None,
            };

            let is_approved = mr.approved.unwrap_or(false) || approver_count > 0;
            let status_not_approved = matches!(
                mr.detailed_merge_status.as_deref(),
                Some("NOT_APPROVED" | "REQUESTED_CHANGES")
            );
            let changes_requested =
                mr.detailed_merge_status.as_deref() == Some("REQUESTED_CHANGES");

            let pending_review = !is_approved || status_not_approved;

            my_prs.push(MyPullRequest {
                number: mr.iid.parse::<u64>().unwrap_or(0),
                title: mr.title,
                url: mr.web_url,
                draft: mr.draft,
                pipeline_status,
                pending_review,
                changes_requested,
                updated_at: mr.updated_at,
            });
        } else if !mr.draft && reviewer_count == 0 && approver_count == 0 {
            others_without_reviewer += 1;
        }
    }

    sort_my_prs(&mut my_prs);

    Ok(RepoMetrics {
        provider: Provider::Gitlab,
        full_name: project.full_path,
        display_name: default_display_name(repo_cfg),
        repo_url: project.web_url,
        total_open,
        mine_open,
        others_without_reviewer,
        my_prs,
        error: None,
    })
}

#[derive(Deserialize)]
struct GlRestMergedMr {
    merged_at: Option<String>,
    references: Option<GlReferences>,
    web_url: Option<String>,
}

#[derive(Deserialize)]
struct GlReferences {
    full: Option<String>,
}

pub async fn fetch_merged_timestamps(
    client: &Client,
    token: &str,
    since: DateTime<Utc>,
    allowed_repos: Option<&HashSet<String>>,
) -> Result<Vec<DateTime<Utc>>, String> {
    let since_iso = urlencoding::encode(&since.to_rfc3339()).into_owned();
    let url = format!(
        "{GITLAB_REST_URL}/merge_requests?state=merged&scope=created_by_me&updated_after={since_iso}&per_page=100"
    );

    let resp = client
        .get(url)
        .header("PRIVATE-TOKEN", token)
        .send()
        .await
        .map_err(|e| format!("Erro ao buscar merges no GitLab: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("GitLab retornou HTTP {}", resp.status()));
    }

    let mrs: Vec<GlRestMergedMr> = resp
        .json()
        .await
        .map_err(|e| format!("Resposta inválida de merges no GitLab: {e}"))?;

    let mut timestamps = Vec::new();
    for mr in mrs {
        let Some(merged_at_str) = mr.merged_at else {
            continue;
        };

        if let Some(allowed) = allowed_repos {
            // references.full vem no formato "group/project!123"
            let project_path = mr
                .references
                .as_ref()
                .and_then(|r| r.full.as_deref())
                .and_then(|f| f.split_once('!').map(|(path, _)| path.to_lowercase()))
                .or_else(|| {
                    mr.web_url.as_deref().and_then(|u| {
                        u.strip_prefix("https://gitlab.com/")
                            .and_then(|rest| rest.split("/-/merge_requests/").next())
                            .map(|p| p.to_lowercase())
                    })
                })
                .unwrap_or_default();

            if !allowed.contains(&project_path) {
                continue;
            }
        }

        if let Ok(dt) = DateTime::parse_from_rfc3339(&merged_at_str) {
            let utc = dt.with_timezone(&Utc);
            if utc >= since {
                timestamps.push(utc);
            }
        }
    }

    Ok(timestamps)
}

#[derive(Deserialize)]
struct GlRestProject {
    path_with_namespace: String,
    description: Option<String>,
    visibility: Option<String>,
}

pub async fn list_repos(
    client: &Client,
    token: &str,
    query: &str,
) -> Result<Vec<RemoteRepoSummary>, String> {
    let encoded = urlencoding::encode(query.trim());
    let url = if query.trim().is_empty() {
        format!(
            "{GITLAB_REST_URL}/projects?membership=true&simple=true&order_by=last_activity_at&per_page=50"
        )
    } else {
        format!(
            "{GITLAB_REST_URL}/projects?membership=true&simple=true&order_by=last_activity_at&per_page=50&search={encoded}"
        )
    };

    let resp = client
        .get(url)
        .header("PRIVATE-TOKEN", token)
        .send()
        .await
        .map_err(|e| format!("Erro ao listar projetos no GitLab: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("GitLab retornou HTTP {}", resp.status()));
    }

    let projects: Vec<GlRestProject> = resp
        .json()
        .await
        .map_err(|e| format!("Erro ao ler projetos do GitLab: {e}"))?;

    Ok(projects
        .into_iter()
        .map(|p| RemoteRepoSummary {
            provider: Provider::Gitlab,
            full_name: p.path_with_namespace,
            description: p.description,
            private: p.visibility.as_deref() != Some("public"),
        })
        .collect())
}
