# Contributing · 参与维护

Link the chapter, runnable example or CLI command that a learner would try. Keep the English and Chinese explanations in sync and show the expected output.

## Branch and pull request

1. Start from the latest `main`. Use a short-lived `type/slug` branch with lowercase letters, digits and hyphens. Keep each pull request focused on one change.
2. Use `type(scope): summary` for commits and the PR title. The scope is optional. Add `!` before the colon for breaking changes. Limit the title to 72 characters. Put motivation, test results and gaps in the body.
3. Update the [changelog](CHANGELOG.md) for user-facing changes. Once checks pass, choose **Squash and merge** and confirm the final subject matches the PR title.

| Example | Value |
| --- | --- |
| Branch | `fix/empty-snapshot` |
| Subject | `fix(cli): keep existing snapshots when history is missing` |

Use one of `feat` · `fix` · `docs` · `refactor` · `test` · `perf` · `ci` · `build` · `chore` · `style` · `revert`.

[Contribution checks](.github/workflows/contributions.yml) validate human PR titles and same-repository branch names. Direct pushes to `main` get warnings only. On the first run after merging a human PR, cleanup only removes a matching branch in this repository if it is unprotected, unchanged and unused by other open PRs.

从最新的 `main` 建分支，分支和标题格式见上表。标题不超过 72 个字符，正文记录动机、验证结果和未测项。检查通过后压缩合并，保留 PR 标题。

## Verification · 验证

Run the first two commands on Rust 1.85.0 and stable. Run the last two on stable.

```sh
cargo test --locked --all-targets
cargo test --locked --doc
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
```

Exercise starters may fail by design. For task manager changes, test with synthetic tasks in a temporary directory. Check both a successful operation and a failed write or read.

章节变更请同步中英说明。前两项在 Rust 1.85.0 和 stable 上执行，后两项使用 stable。任务管理器只用临时目录和模拟任务，保留练习起始代码的预期失败。

## Releases · 发布

Tag a tested `main` commit as `vX.Y.Z`. Bump patch for fixes, minor for compatible features and major for breaking changes. Use [GitHub Releases](https://github.com/jialePi/rust-learning-project/releases) to generate [categorized notes](.github/release.yml). Add migration steps and known limitations. Keep published tags immutable. Use `snapshot/YYYY-MM-DD` only for historical snapshots.

正式版只标记已验证的提交。发布时附升级步骤和已知限制，旧标签保持不动，日期快照单独保留。
