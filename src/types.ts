export type Provider = "github" | "gitlab";

export type PipelineStatus = "failed" | "running" | "success" | "none";

export interface RepoConfig {
  provider: Provider;
  full_name: string;
  label?: string | null;
}

export interface WindowBounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface AppConfig {
  github_token: string;
  gitlab_token: string;
  refresh_interval_minutes: number;
  merged_only_configured_repos: boolean;
  pinned_to_desktop: boolean;
  start_with_windows: boolean;
  repos: RepoConfig[];
  window_bounds?: WindowBounds | null;
}

export interface MyPullRequest {
  number: number;
  title: string;
  url: string;
  draft: boolean;
  pipeline_status: PipelineStatus;
  pending_review: boolean;
  changes_requested: boolean;
  updated_at: string;
}

export interface RepoMetrics {
  provider: Provider;
  full_name: string;
  display_name: string;
  repo_url: string;
  total_open: number;
  mine_open: number;
  others_without_reviewer: number;
  my_prs: MyPullRequest[];
  error?: string | null;
}

export interface MergedCounts {
  last_1h: number;
  last_2h: number;
  last_2d: number;
}

export interface DashboardSnapshot {
  updated_at: string;
  github_user?: string | null;
  gitlab_user?: string | null;
  merged: MergedCounts;
  repos: RepoMetrics[];
  warnings: string[];
}

export interface ConnectionTestResult {
  ok: boolean;
  username?: string | null;
  error?: string | null;
}

export interface RemoteRepoSummary {
  provider: Provider;
  full_name: string;
  description?: string | null;
  private: boolean;
}
