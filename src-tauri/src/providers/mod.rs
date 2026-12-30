pub mod github;
pub mod gitlab;

use crate::models::{
    AppConfig, DashboardSnapshot, MergedCounts, MyPullRequest, PipelineStatus, Provider,
    RepoConfig, RepoMetrics,
};
use chrono::{DateTime, Duration, Utc};
use futures::future::join_all;
use reqwest::Client;
use std::collections::HashSet;

pub fn build_http_client() -> Result<Client, String> {
    Client::builder()
        .user_agent("git-desk-widget/0.1.0")
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| format!("Falha ao inicializar cliente HTTP: {e}"))
}

pub fn default_display_name(repo: &RepoConfig) -> String {
    if let Some(label) = repo.label.as_deref().map(str::trim) {
        if !label.is_empty() {
            return label.to_string();
        }
    }
    repo.full_name
        .rsplit('/')
        .next()
        .unwrap_or(&repo.full_name)
        .to_string()
}

/// Ordena os PRs/MRs do usuário colocando problemas de pipeline primeiro, depois revisão pendente.
pub fn sort_my_prs(prs: &mut [MyPullRequest]) {
    prs.sort_by(|a, b| {
        let priority = |pr: &MyPullRequest| -> u8 {
            match (pr.pipeline_status, pr.changes_requested, pr.pending_review) {
                (PipelineStatus::Failed, _, _) => 0,
                (_, true, _) => 1,
                (_, _, true) => 2,
                (PipelineStatus::Running, _, _) => 3,
                _ => 4,
            }
        };
        priority(a)
            .cmp(&priority(b))
            .then_with(|| b.updated_at.cmp(&a.updated_at))
    });
}

fn accumulate_merged_counts(
    timestamps: &[DateTime<Utc>],
    now: DateTime<Utc>,
    counts: &mut MergedCounts,
) {
    let one_hour_ago = now - Duration::hours(1);
    let two_hours_ago = now - Duration::hours(2);
    let two_days_ago = now - Duration::days(2);

    for ts in timestamps {
        if *ts >= one_hour_ago {
            counts.last_1h += 1;
        }
        if *ts >= two_hours_ago {
            counts.last_2h += 1;
        }
        if *ts >= two_days_ago {
            counts.last_2d += 1;
        }
    }
}

/// Busca todos os dados de GitHub e GitLab em paralelo e retorna o snapshot consolidado.
pub async fn fetch_dashboard(client: &Client, config: &AppConfig) -> DashboardSnapshot {
    let now = Utc::now();
    let since_48h = now - Duration::days(2);
    let mut warnings = Vec::new();

    let gh_token = config.github_token.trim();
    let gl_token = config.gitlab_token.trim();

    // 1. Descobre o username autenticado em cada plataforma (em paralelo)
    let gh_user_fut = async {
        if gh_token.is_empty() {
            None
        } else {
            match github::fetch_username(client, gh_token).await {
                Ok(u) => Some(Ok(u)),
                Err(e) => Some(Err(e)),
            }
        }
    };

    let gl_user_fut = async {
        if gl_token.is_empty() {
            None
        } else {
            match gitlab::fetch_username(client, gl_token).await {
                Ok(u) => Some(Ok(u)),
                Err(e) => Some(Err(e)),
            }
        }
    };

    let (gh_user_res, gl_user_res) = tokio::join!(gh_user_fut, gl_user_fut);

    let github_user = match gh_user_res {
        Some(Ok(u)) => Some(u),
        Some(Err(e)) => {
            warnings.push(format!("GitHub: {e}"));
            None
        }
        None => None,
    };

    let gitlab_user = match gl_user_res {
        Some(Ok(u)) => Some(u),
        Some(Err(e)) => {
            warnings.push(format!("GitLab: {e}"));
            None
        }
        None => None,
    };

    // 2. Prepara filtros opcionais para contagem de merges integrados
    let gh_allowed: Option<HashSet<String>> = if config.merged_only_configured_repos {
        Some(
            config
                .repos
                .iter()
                .filter(|r| r.provider == Provider::Github)
                .map(|r| r.full_name.trim().to_lowercase())
                .collect(),
        )
    } else {
        None
    };

    let gl_allowed: Option<HashSet<String>> = if config.merged_only_configured_repos {
        Some(
            config
                .repos
                .iter()
                .filter(|r| r.provider == Provider::Gitlab)
                .map(|r| r.full_name.trim().to_lowercase())
                .collect(),
        )
    } else {
        None
    };

    // 3. Busca métricas de cada repositório + merges das últimas 48h tudo em paralelo
    let repo_futures = config.repos.iter().map(|repo| {
        let gh_user = github_user.as_deref();
        let gl_user = gitlab_user.as_deref();
        async move {
            match repo.provider {
                Provider::Github => {
                    if gh_token.is_empty() {
                        return repo_error(repo, "Token do GitHub não configurado.");
                    }
                    match github::fetch_repo_metrics(client, gh_token, repo, gh_user).await {
                        Ok(metrics) => metrics,
                        Err(e) => repo_error(repo, &e),
                    }
                }
                Provider::Gitlab => {
                    if gl_token.is_empty() {
                        return repo_error(repo, "Token do GitLab não configurado.");
                    }
                    match gitlab::fetch_repo_metrics(client, gl_token, repo, gl_user).await {
                        Ok(metrics) => metrics,
                        Err(e) => repo_error(repo, &e),
                    }
                }
            }
        }
    });

    let gh_merged_fut = async {
        if github_user.is_some() && !gh_token.is_empty() {
            github::fetch_merged_timestamps(client, gh_token, since_48h, gh_allowed.as_ref()).await
        } else {
            Ok(Vec::new())
        }
    };

    let gl_merged_fut = async {
        if gitlab_user.is_some() && !gl_token.is_empty() {
            gitlab::fetch_merged_timestamps(client, gl_token, since_48h, gl_allowed.as_ref()).await
        } else {
            Ok(Vec::new())
        }
    };

    let (repos, gh_merged_res, gl_merged_res) =
        tokio::join!(join_all(repo_futures), gh_merged_fut, gl_merged_fut);

    let mut merged = MergedCounts::default();

    match gh_merged_res {
        Ok(timestamps) => accumulate_merged_counts(&timestamps, now, &mut merged),
        Err(e) => warnings.push(format!("GitHub (merges): {e}")),
    }

    match gl_merged_res {
        Ok(timestamps) => accumulate_merged_counts(&timestamps, now, &mut merged),
        Err(e) => warnings.push(format!("GitLab (merges): {e}")),
    }

    DashboardSnapshot {
        updated_at: now.to_rfc3339(),
        github_user,
        gitlab_user,
        merged,
        repos,
        warnings,
    }
}

fn repo_error(repo: &RepoConfig, msg: &str) -> RepoMetrics {
    let base = match repo.provider {
        Provider::Github => "https://github.com",
        Provider::Gitlab => "https://gitlab.com",
    };
    RepoMetrics {
        provider: repo.provider,
        full_name: repo.full_name.clone(),
        display_name: default_display_name(repo),
        repo_url: format!("{base}/{}", repo.full_name.trim_matches('/')),
        total_open: 0,
        mine_open: 0,
        others_without_reviewer: 0,
        my_prs: Vec::new(),
        error: Some(msg.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merged_counts_buckets_1h_2h_2d() {
        let now = Utc::now();
        let timestamps = vec![
            now - Duration::minutes(15), // entra em 1h, 2h e 2d
            now - Duration::minutes(90), // entra em 2h e 2d
            now - Duration::hours(10),   // entra apenas em 2d
            now - Duration::hours(50),   // fora das 48h
        ];

        let mut counts = MergedCounts::default();
        accumulate_merged_counts(&timestamps, now, &mut counts);

        assert_eq!(counts.last_1h, 1);
        assert_eq!(counts.last_2h, 2);
        assert_eq!(counts.last_2d, 3);
    }

    #[test]
    fn my_prs_prioritizes_failed_pipeline_then_pending_review() {
        let mut prs = vec![
            MyPullRequest {
                number: 1,
                title: "Pronto".into(),
                url: "https://example.com/1".into(),
                draft: false,
                pipeline_status: PipelineStatus::Success,
                pending_review: false,
                changes_requested: false,
                updated_at: "2026-12-30T20:00:00Z".into(),
            },
            MyPullRequest {
                number: 2,
                title: "Aguardando review".into(),
                url: "https://example.com/2".into(),
                draft: false,
                pipeline_status: PipelineStatus::Success,
                pending_review: true,
                changes_requested: false,
                updated_at: "2026-12-30T19:00:00Z".into(),
            },
            MyPullRequest {
                number: 3,
                title: "Pipeline quebrada".into(),
                url: "https://example.com/3".into(),
                draft: false,
                pipeline_status: PipelineStatus::Failed,
                pending_review: false,
                changes_requested: false,
                updated_at: "2026-12-30T18:00:00Z".into(),
            },
        ];

        sort_my_prs(&mut prs);
        let numbers: Vec<u64> = prs.iter().map(|p| p.number).collect();
        assert_eq!(numbers, vec![3, 2, 1]);
    }
}

