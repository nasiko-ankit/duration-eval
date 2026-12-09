# duration-eval

A shared starting point for running **model evals on [app.nasiko.com](https://app.nasiko.com)**.

You give Claude Code one small, well-defined coding task in your fork of this repo. Nasiko's
Evals turns that session into a benchmark task and replays it on other models (your LLM
configs), so you can see which models solve it just as well, and what each costs.

## The task

`src/lib.rs` has a function, `parse_duration`, that turns text into a length of time but only
understands whole seconds (`90s`). The task is to make it read anything a person would
reasonably type (`1h30m`, `500ms`, `1.5h`) and reject nonsense with a clear error. The exact
request is in [`TASK.md`](TASK.md).

It looks easy, but doing it correctly has traps: `1ms` versus `1m`, decimals, huge numbers
that must not crash, repeated units. That is what separates strong models from weak ones.

## Before you start

1. **An account on app.nasiko.com.**
2. **The Nasiko CLI, reporting your Claude Code sessions with chat history.**
   ```sh
   curl -fsSL https://registry.nasiko.com/r/nasiko/install | bash
   nasiko connect https://app.nasiko.com
   nasiko connect
   ```
   In the second `nasiko connect`, select Claude Code, answer **Yes** to reporting sessions,
   and **Yes to "Also send chat history"**. Evals builds the task from your prompts and edits,
   so a session synced without chat history cannot become a task.
3. **GitHub connected** in app.nasiko.com (Evals → Connect GitHub), with an account that can
   read your fork.
4. **Rust** (`cargo`) installed.

## Steps

1. **Fork** this repo on GitHub, then **clone your fork** (not this repo). Evals reads the
   repository from your clone's `origin`, so it must be the fork you push to.
   ```sh
   git clone https://github.com/<you>/duration-eval && cd duration-eval
   git checkout -b attempt
   ```
2. **Start a new Claude Code session** in that folder and paste the request from
   [`TASK.md`](TASK.md). Let it write the tests, see them fail, then write the fix.
3. **Make one commit** with the fix and the tests together. Check `cargo test` passes.
4. **Push within 2 hours** of the session, and open a pull request against this repo.
   ```sh
   git push -u origin attempt
   ```
5. **Run the eval** on app.nasiko.com: **Evals → New eval**, pick your session (it should be
   labelled `ready`), wait while the task is built and screened, then pick the models to
   compare and run.

## Rules

- **Clone your fork**, push to your fork.
- **One commit**, containing both the fix and `tests/duration.rs`. A commit without tests gives
  no task (`no_tests`).
- **Push within 2 hours** of the session, or the commit is not linked to it (`no_commit`).
- **Pull requests are never merged.** `main` stays the untouched starting point, so every
  attempt solves the same problem.

## If your session is not `ready`

| Label | Meaning | Fix |
|---|---|---|
| `no_commit` | No pushed commit linked to the session | Clone was not your fork, or pushed too late, or not pushed |
| `no_tests` | The commit changes no tests | Add `tests/duration.rs` to the same commit |
| `no_code` | The session made no code change | Redo the task in a new session |

Sessions only appear if they were synced with chat history; re-run `nasiko connect` and answer
Yes to chat history if yours is missing.
