---
name: pr-review
description: >-
  Review a GPUI pull request by number: check it out, rebase it onto the
  latest upstream main, explain the problem it solves and the approach it
  takes, run an agent code review, and rename the Delta thread to
  "PR Review <number>: <title>". Invoke only when the user runs
  /pr-review <number> or explicitly asks for this workflow.
argument-hint: <pr-number> [review-level]
disable-model-invocation: true
---

# Review a pull request

Arguments: `<pr-number>` (required) and an optional review level
(`low`, `medium`, `high` or `xhigh`; default `high`). Stop and ask if no PR
number was given.

The upstream repository is `zed-industries/gpui`. Pass
`--repo zed-industries/gpui` to every `gh` command. This workflow is read-only
toward GitHub: never push, comment, approve, or edit the PR.

## 1. Fetch the PR

1. Find the upstream remote: the one in `git remote -v` whose URL points at
   `zed-industries/gpui`. Below it is `<upstream>`.
2. Read the PR metadata:

   ```sh
   gh pr view <n> --repo zed-industries/gpui --json number,title,author,state,isDraft,baseRefName,headRefName,headRepositoryOwner,body,url,closingIssuesReferences,labels,reviewDecision,commits,files
   ```

   Stop if the PR doesn't exist. Note if it is closed, merged or a draft, and
   continue.
3. Fetch the PR head and the latest main. This works for PRs from forks too:

   ```sh
   git fetch <upstream> main "+pull/<n>/head:refs/heads/pr-review/<n>"
   ```

## 2. Check out and rebase onto main

If the worktree has uncommitted changes, stop and ask first. Don't save or
discard them yourself.

Complete the rebase before reviewing. Resolve conflicts locally, preserving
the intent of both sides and keeping unrelated upstream changes intact.

If the repository has a `.jj` directory, use jj:

```sh
jj --no-pager git import
jj --no-pager rebase -b pr-review/<n> -d main@<upstream>
```

With jj, resolve conflicts in the rebased commits, oldest first. Use
`jj edit <change-id>` to fix each conflicted commit and let jj rebase its
descendants. Once the PR history is conflict-free, run `jj --no-pager new pr-review/<n>`.

Otherwise use git:

```sh
git switch pr-review/<n>
GIT_EDITOR=true git rebase <upstream>/main
```

Whenever git stops for conflicts, resolve them, stage the resolved files,
and run `GIT_EDITOR=true git rebase --continue`. Repeat until it finishes.

Then, if the PR touches Rust code, run `cargo check --locked` on the affected
crates (`-p <crate>`) to catch breakage that the rebase caused. Report a
failure. Don't fix it.

## 3. Understand the change

Before you write anything, read:

- The PR body and its linked issues
  (`gh issue view <m> --repo zed-industries/gpui --comments`).
- The discussion so far:
  `gh pr view <n> --repo zed-industries/gpui --comments` and inline review
  comments
  (`gh api repos/zed-industries/gpui/pulls/<n>/comments --paginate`).
- The full diff against main (`git diff <upstream>/main...HEAD`, or
  `jj --no-pager diff --git -r 'main@<upstream>..at'`). Also read the
  surrounding code that the diff relies on, not only the hunks.

## 4. Give the rundown

Present this to the user:

- **Problem:** what is broken or missing, who notices it and how, and which
  platforms or backends it affects. Base this on the issue and the code, not
  only on the PR description. If the PR's claim doesn't match what the code
  shows, say so.
- **Approach:** how the change solves the problem, the key files and types it
  touches (link to them), and any design choices or alternatives worth
  noting. Also say whether it follows `AGENTS.md` and `CONTRIBUTING.md`: does
  it add a `release_notes/` fragment with any needed migration steps when
  applications would notice the change, cover every backend, and include a
  regression test?
- **Status:** rebase and check results, draft or open state, existing review
  decisions, and unresolved reviewer threads. Mention only noteworthy
  conflicts, such as competing behavior changes, and briefly explain how you
  resolved them. Omit routine fixes like import ordering or formatting.

## 5. Agent review

Invoke the `code-review` skill with the review level on the local rebased
change. Don't pass
`--comment`, `--fix` or `--post`. Never use `max` or `ultra` unless the user
asked for that level. If the `code-review` skill isn't available, spawn one
review subagent instead. Give it the diff range and the PR description, not
your own conclusions, and ask it for correctness bugs and `AGENTS.md`
violations.

Compare each finding against the upstream main revision used for the rebase.
A changed line alone doesn't establish that the PR caused a problem. If you
can't establish attribution, flag the uncertainty under **Status** instead
of guessing.

After the rundown, report findings in separate sections, most severe first
within each:

- **PR findings:** Explain what the PR introduces or makes worse, including
  any new path to an existing bug. Report only the added impact. If there
  are none, say so explicitly.
- **Pre-existing issues:** List relevant problems that already occur on
  main and are unchanged by the PR. Give the evidence from main and omit
  this section if empty.

End with a one-line verdict based only on PR findings. Pre-existing issues
are follow-ups, not reasons to block the PR.

## 6. Rename the thread

As the last step, rename this Delta thread with the `delta_thread` tool. Do
this even if an earlier step stopped, as long as you have the PR title:

```
rename current 'PR Review <n>: <title>'
```

Use the PR title exactly as GitHub shows it. Escape any single quotes in it
for the shell-style quoting. If the tool is unavailable, tell the user that
the thread wasn't renamed.

Leave the `pr-review/<n>` branch and the checkout in place so that the user
can keep exploring.
