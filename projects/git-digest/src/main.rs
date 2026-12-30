use anyhow::{Context, Result, bail};
use clap::Parser;
use serde::Serialize;
use std::{collections::BTreeMap, path::PathBuf, process::Command};

/// 按作者邮箱统计多个本地 Git 仓库的提交。
#[derive(Parser)]
struct Args {
    /// 仓库目录，可重复传入。
    #[arg(required = true)]
    repos: Vec<PathBuf>,
    #[arg(long)]
    since: String,
    #[arg(long)]
    until: Option<String>,
    #[arg(long)]
    email: Option<String>,
    #[arg(long)]
    json: bool,
    /// 默认仅统计 HEAD 可达提交；开启后统计所有 refs。
    #[arg(long)]
    all: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct RepoReport {
    repository: String,
    commits: usize,
    authors: BTreeMap<String, usize>,
}

fn summarize(repo: String, output: &str, email: Option<&str>) -> Result<RepoReport> {
    let mut authors = BTreeMap::new();
    let mut commits = 0;
    for line in output.lines() {
        let (hash, author) = line
            .split_once('\t')
            .context("Git output missing separator")?;
        if hash.is_empty() || author.is_empty() {
            bail!("Git record missing hash or author");
        }
        if email.is_some_and(|wanted| !author.eq_ignore_ascii_case(wanted)) {
            continue;
        }
        *authors.entry(author.to_ascii_lowercase()).or_insert(0) += 1;
        commits += 1;
    }
    Ok(RepoReport {
        repository: repo,
        commits,
        authors,
    })
}

fn read_repo(repo: &PathBuf, args: &Args) -> Result<RepoReport> {
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(repo)
        .args(["log", "--no-merges", "--format=%H%x09%ae"])
        .arg(format!("--since={}", args.since));
    if let Some(until) = &args.until {
        cmd.arg(format!("--until={until}"));
    }
    if args.all {
        cmd.arg("--all");
    }
    let output = cmd.output().context("cannot launch git")?;
    if !output.status.success() {
        bail!("git log failed for {}", repo.display());
    }
    let output = String::from_utf8(output.stdout).context("git output is not UTF-8")?;
    summarize(repo.display().to_string(), &output, args.email.as_deref())
}

fn main() -> Result<()> {
    let args = Args::parse();
    let reports: Vec<_> = args
        .repos
        .iter()
        .map(|repo| read_repo(repo, &args))
        .collect::<Result<_>>()?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&reports)?);
    } else {
        for r in &reports {
            println!("{}: {} commits", r.repository, r.commits);
            for (author, count) in &r.authors {
                println!("  {author}: {count}");
            }
        }
        println!(
            "Total (per repository): {}",
            reports.iter().map(|r| r.commits).sum::<usize>()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_email_without_case() {
        let r = summarize(
            "repo".into(),
            "a\tA@example.org\nb\ta@example.org\nc\tb@example.org",
            Some("a@example.org"),
        )
        .unwrap();
        assert_eq!(r.commits, 2);
        assert_eq!(r.authors["a@example.org"], 2);
    }
    #[test]
    fn malformed_and_empty() {
        assert!(summarize("repo".into(), "bad", None).is_err());
        assert_eq!(summarize("repo".into(), "", None).unwrap().commits, 0);
    }
}
