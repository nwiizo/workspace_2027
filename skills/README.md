# Skills

繰り返し使う作業手順を `スキル名/SKILL.md` にまとめます。冒頭の `name` と `description` で名前と使いどころを示し、本文に必要な入力、手順、完了条件、使用例を書きます。長い資料は同じディレクトリの `references/` に置きます。

このリポジトリで使うスキルは `.agents/skills/` から相対リンクで参照します。たとえば「`$add-workspace-project` で、接続数ごとに待ち時間を比較する実験を追加して」と依頼すると、Labs の目次も更新します。

## Nwiizo Skills

判断に迷ったら、何を優先するか、何を測るか、実際に効果があるかのうち、まだ答えが出ていない問いから始めます。Codex では `$nwiizo-design-principles`、Claude Code では `/nwiizo-design-principles` のように呼び出します。3件とも `.agents/skills/` と `.claude/skills/` が同じ本文を参照します。

| スキル | 使いどころ | 依頼例 |
| --- | --- | --- |
| [nwiizo-design-principles](nwiizo-design-principles/) | 長く使える意思決定の原則を決める | どこまで手順を共通化し、どの権限は個別に管理するか |
| [nwiizo-project-goals](nwiizo-project-goals/) | プロジェクト全体とサブシステムの成功を測る | CI が速くなったとき、利用者に早く届いたかをどう測るか |
| [nwiizo-empirical-research](nwiizo-empirical-research/) | 新しい依頼を原則やスキルと照らし合わせ、比較実験で採否を決める | CI の並列度を上げる案を実際の変更履歴で検証して |

[CI の比較例](nwiizo-empirical-research/references/ci-parallelism.md) では、同じ8分の短縮でも、レビューの終了時刻によって配布が早まる幅が変わる理由を追えます。

## Workspace Skills

| プロジェクト | 使いどころ |
| --- | --- |
| [define-agent-task](define-agent-task/) | 任せる範囲と、作業を終えるために必要な証拠を決める |
| [add-workspace-project](add-workspace-project/) | プロジェクトを追加・移動するときに目次と Git の追跡対象を照合する |
| [evaluate-agent-change](evaluate-agent-change/) | 失敗を再現し、変更前後で改善と回帰を調べる |

[追加方法](../README.md#adding-a-project) · [Harnesses](../harnesses/) · [Docs](../docs/)
