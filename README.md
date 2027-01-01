# workspace_2027 🛠️

**Build. Learn. Ship.** *(and mass produce it.)*

This is where I build tools, run experiments, and test ideas in 2027. Each project has its own dependencies and setup instructions. Most project notes are in Japanese.

## Development and Distribution

| Directory | What you'll find |
| --- | --- |
| [Tools](tools/) | Command-line tools and terminal interfaces |
| [Apps](apps/) | Desktop apps, web apps, and services |
| [Libraries](libraries/) | Reusable packages and their APIs |
| [Plugins](plugins/) | Extensions for editors, browsers, and other applications |

## AI and Automation

Choose a [Nwiizo Skill](skills/README.md#nwiizo-skills) for the decision at hand. You can trace a delivery delay, decide where to draw a system boundary, check whether an old API can be retired, or test how well an automated judge catches errors.

Start with [Agent Tasks](docs/agent-tasks/README.md) to define the scope of a task and its acceptance criteria. [Evaluations](docs/evaluations/README.md) shows how to reproduce a failure and check whether a change fixes it.

| Directory | What you'll find |
| --- | --- |
| [Docs](docs/) | Guides and worked examples shared across projects |
| [Agents](agents/) | Agent roles, permissions, and handoff instructions |
| [Skills](skills/) | Reusable instructions and references for recurring tasks |
| [Harnesses](harnesses/) | Test runners that replay inputs and check outcomes |

## Experiments and Presentations

| Directory | What you'll find |
| --- | --- |
| [Samples](samples/) | Small programs that explore a single question |
| [Labs](labs/) | Experiments and benchmarks that compare alternatives |
| [Infrastructure](infrastructure/) | Test environments with setup and teardown instructions |
| [Contests](contests/) | Contest solutions, tests, and scores |
| [Talks](talks/) | Slides, demos, and workshop exercises |

## Adding a Project

Choose a directory based on the project's main purpose. Develop reusable tools that ship independently in their own repositories. Link each public repository under **External Repositories** in the relevant directory's README and describe what the tool does.

For projects hosted here, keep the code, tests, and usage instructions together. Add one row to the directory's README using this format.

    | [Project name](project-directory/) | What the project does |

Stage the project and its index entry, then run these checks from the repository root. You'll need Git and a Rust toolchain that supports the 2024 edition.

```sh
git diff --cached --check
cargo run --quiet --locked --offline --manifest-path harnesses/workspace-check/Cargo.toml
```

See [workspace-check](harnesses/workspace-check/README.md) for help with errors. To have an agent register a project, use [add-workspace-project](skills/add-workspace-project/SKILL.md).

[Technical blog](https://syu-m-5151.hatenablog.com/) · [Friend License](LICENSE)
