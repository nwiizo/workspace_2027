# Skills

繰り返し使う作業手順を `スキル名/SKILL.md` にまとめます。冒頭の `name` と `description` で名前と使いどころを示し、本文に必要な入力、手順、完了条件、使用例を書きます。長い資料は同じディレクトリの `references/` に置きます。

このリポジトリで使うスキルは `.agents/skills/` から相対リンクで参照します。たとえば「`$add-workspace-project` で、接続数ごとに待ち時間を比較する実験を追加して」と依頼すると、Labs の目次も更新します。

| プロジェクト | 使いどころ |
| --- | --- |
| [define-agent-task](define-agent-task/) | 任せる範囲と、作業を終えるために必要な証拠を決める |
| [add-workspace-project](add-workspace-project/) | プロジェクトを追加・移動するときに目次と Git の追跡対象を照合する |
| [evaluate-agent-change](evaluate-agent-change/) | 失敗を再現し、変更前後で改善と回帰を調べる |

[追加方法](../README.md#adding-a-project) · [Harnesses](../harnesses/) · [Docs](../docs/)
