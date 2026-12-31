# workspace_2027 Agent Guide

各プロジェクトは独立している。[ルートの目次](README.md)から対象を選び、その場所までの `AGENTS.md` と `CLAUDE.md`、対象の README と設定ファイルを確認する。作業前後に Git の状態と差分を確認し、並行作業と個人用ファイルを保つ。

ルートや各区分の README、GitHub の About を更新するときは、[表記と掲載範囲のルール](.agents/rules/documentation.md) を確認する。

## Agent Workflows

- 開発の遅れ、設計の境界、移行、性能調査、エージェントの実行や評価では、[Nwiizo Skills](skills/README.md#nwiizo-skills) から今回の判断に合う手順を選ぶ。
- 設計の優先順位は [nwiizo-design-principles](skills/nwiizo-design-principles/SKILL.md)、全体と各部の成功条件は [nwiizo-project-goals](skills/nwiizo-project-goals/SKILL.md)、新しい案と現状の比較は [nwiizo-empirical-research](skills/nwiizo-empirical-research/SKILL.md) を参照する。
- 作業範囲や完了条件を決めるときは [define-agent-task](skills/define-agent-task/SKILL.md) を参照する。
- プロジェクトを追加・移動するときは [add-workspace-project](skills/add-workspace-project/SKILL.md) で目次と登録先を確認する。
- エージェントやスキルの変更を評価するときは [evaluate-agent-change](skills/evaluate-agent-change/SKILL.md) と [評価例](docs/evaluations/README.md) を参照する。

## Adding a Project

- 主な用途で置き場所を一つ選ぶ。プロジェクト専用のテストやスキルはその中に置く。共通で使う場合は [Agents](agents/README.md)、[Skills](skills/README.md)、[Harnesses](harnesses/README.md) の説明を確認する。
- 該当する区分の目次にプロジェクトを追加する。起動コマンド、必要なサービス、ソフトウェアのバージョン、確認できる結果は各プロジェクトの README にまとめる。
- 実行環境の再現に使うロックファイルはコードと一緒に管理する。依存関係を更新するときは、既存の利用手順と外部サービスとのやり取りを確かめる。
- 原稿用の `blogs/` では空の `.gitkeep` だけを追跡し、README や原稿は手元に残す。認証情報、私用資料、生の実行ログ、ビルド成果物は追加しない。

## Verification

新しい動作には利用者の操作に沿ったテストを、不具合には再現テストを加える。対象プロジェクトのルートで必要な検査を実行する。時間のしきい値を検証する場合は、並列ビルドの影響を切り分ける。

- Rust では複数の worktree を使う場合に初回ビルド前から kache を有効にする。アプリケーションの失敗は `Result` で返し、独自エラーには `thiserror` を使う。本番コードで `.unwrap()` は使わない。

  ```sh
  rtk proxy cargo fmt --all --check
  rtk proxy cargo clippy --workspace --all-targets --all-features -- -D warnings
  rtk proxy cargo test --workspace --all-targets
  ```

  ライブラリがある場合は `rtk proxy cargo test --workspace --doc` も実行する。
- Go は変更ファイルに gofmt を適用し、golangci-lint と `go test -race ./...` を実行する。
- TypeScript はロックファイルに対応したパッケージマネージャーで lint、型検査、テストを実行する。Python では採用している Ruff、pytest などの設定に従う。
- 文書の変更では相対リンクとコマンドを確認する。手元でのみ成立するリンクがないか、Git の追跡対象と照合する。

## Submission

作業ブランチを使い、コミットと push は依頼があるときに行う。コミット名は Conventional Commits に従う。ステージした差分は [workspace-check](harnesses/workspace-check/README.md) と `git diff --cached --check` で確認する。PR には対象、変更後の動作、検証結果を書く。
