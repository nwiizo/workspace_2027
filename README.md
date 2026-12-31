# workspace_2027 🛠️

**Build. Learn. Ship.** *(and mass produce it.)*

2027年の実験と開発の記録です。2026年は `tools/` に CLI からスキルまで50件が集まりました。今年は「何に使うか」で置き場所を選べます。右端のリンクから前年の実例を読めます。

## Development and Distribution

| 入口 | 置くもの | 2026年の例 |
| --- | --- | --- |
| [Tools](tools/) | ターミナルから使う CLI と TUI | [lazyssh](https://github.com/nwiizo/workspace_2026/tree/main/tools/lazyssh) |
| [Apps](apps/) | デスクトップアプリ、Web アプリ、サービス | [poppo](https://github.com/nwiizo/workspace_2026/tree/main/tools/poppo) |
| [Libraries](libraries/) | ほかのプログラムから呼び出すライブラリ | [design-gate-core](https://github.com/nwiizo/workspace_2026/tree/main/tools/design-gate-core) |
| [Plugins](plugins/) | エディタやブラウザなどの拡張機能 | [rex.nvim](https://github.com/nwiizo/workspace_2026/tree/main/tools/rex.nvim) |

## AI and Automation

エージェントに仕事を頼むときは [作業範囲と完了条件](docs/agent-tasks/README.md) を、変更の効果を調べるときは [評価の進め方](docs/evaluations/README.md) を参照してください。どちらも、目次に載ったスキルを使えなかった例から始めます。

| 入口 | 置くもの | 2026年の例 |
| --- | --- | --- |
| [Docs](docs/) | プロジェクトをまたいで使う判断基準と事例 | [作業ガイド](https://github.com/nwiizo/workspace_2026/blob/main/AGENTS.md) |
| [Agents](agents/) | エージェントの役割、権限、引き継ぎ方 | [architecture-modernization-agents](https://github.com/nwiizo/workspace_2026/tree/main/tools/architecture-modernization-agents) |
| [Skills](skills/) | 特定の作業を繰り返すための手順と資料 | [shuhari](https://github.com/nwiizo/workspace_2026/blob/main/tools/shuhari/SKILL.md) |
| [Harnesses](harnesses/) | 同じ入力で処理を実行し、結果を判定する仕組み | [kata-eval](https://github.com/nwiizo/workspace_2026/tree/main/tools/kata-eval) |

## Experiments and Presentations

| 入口 | 置くもの | 2026年の例 |
| --- | --- | --- |
| [Samples](samples/) | 一つの問いを確かめる小さなコード | [cargo-mutants-sample](https://github.com/nwiizo/workspace_2026/tree/main/samples/cargo-mutants-sample) |
| [Labs](labs/) | 条件を変えて比較する実験、ベンチマーク | [mysql-pool-lab](https://github.com/nwiizo/workspace_2026/tree/main/samples/mysql-pool-lab) |
| [Infrastructure](infrastructure/) | 構築から破棄まで試せる環境 | [argocd-pr-preview-demo](https://github.com/nwiizo/workspace_2026/tree/main/infrastructure/argocd-pr-preview-demo) |
| [Contests](contests/) | 大会ごとの解法、検証、スコア | [isucon14](https://github.com/nwiizo/workspace_2026/tree/main/contests/isucon14) |
| [Talks](talks/) | 登壇やワークショップの資料と実演コード | [rust-types-as-walls](https://github.com/nwiizo/workspace_2026/tree/main/samples/rust-types-as-walls) |

## Adding a Project

たとえば接続プールのサイズごとに待ち時間を比べるなら、`labs/pool-wait/` にコードと README を置き、[Labs の目次](labs/README.md) に1行加えます。

    | [pool-wait](pool-wait/) | 接続プールのサイズを変えて待ち時間を比べる |

一緒に変更するコードや資料は同じプロジェクトにまとめます。たとえば、アプリ専用のテストはアプリの隣に置き、複数のアプリから独立して使える評価環境は `harnesses/` に置きます。

変更をステージしたら、リポジトリのルートで目次と Git の追跡対象を照合します。Git と Rust 2024 edition 対応の Cargo を使います。

```sh
git diff --cached --check
cargo run --quiet --locked --offline --manifest-path harnesses/workspace-check/Cargo.toml
```

検査内容とエラーの読み方は [workspace-check](harnesses/workspace-check/README.md) にあります。エージェントに追加を依頼するときは [add-workspace-project](skills/add-workspace-project/SKILL.md) を使えます。

## 2026 Archive

[2026年の目次](https://github.com/nwiizo/workspace_2026) から、当時のコードと計測条件を参照できます。以前の結果と比較するときは、ツールチェーン、依存関係のロックファイル、同時に動かした処理を確かめてください。

[じゃあ、おうちで学べる](https://syu-m-5151.hatenablog.com/) · [Friend License](LICENSE)
