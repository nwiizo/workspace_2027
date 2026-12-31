# Skills

繰り返し使う作業手順を `スキル名/SKILL.md` にまとめます。冒頭の `name` と `description` で名前と使いどころを示し、本文に必要な入力、手順、完了条件、使用例を書きます。長い資料は同じディレクトリの `references/` に置きます。

このリポジトリで使うスキルは `.agents/skills/` から相対リンクで参照します。たとえば「`$add-workspace-project` で、接続数ごとに待ち時間を比較する実験を追加して」と依頼すると、Labs の目次も更新します。

## Nwiizo Skills

いま決めたいことからスキルを選びます。たとえば修正が届くのが遅いときは、まず配布までの経緯をたどります。同じ仕様変更で毎回チーム間の調整が必要だと分かったら、次に責任範囲を見直します。

Codex では `$nwiizo-lean-delivery`、Claude Code では `/nwiizo-lean-delivery` のように呼び出します。`nwiizo-*` はすべて `.agents/skills/` と `.claude/skills/` から同じ本文を参照します。

### Flow and Design

| スキル | 使いどころ | 依頼例 |
| --- | --- | --- |
| [nwiizo-lean-delivery](nwiizo-lean-delivery/) | 待ちや手戻りをたどり、次に試す改善を絞る | 実装は早くなったのに、なぜ配布が遅れるのか |
| [nwiizo-build-or-buy](nwiizo-build-or-buy/) | ニーズと依存関係を地図にして投資先を選ぶ | 配送通知はどこを自作し、何を既存の仕組みで賄えるか |
| [nwiizo-change-boundaries](nwiizo-change-boundaries/) | 一緒に変わる規則からシステムとチームの境界を見直す | 送料の変更を一つのチームで完結できるか |

[配布が遅れた一件](nwiizo-lean-delivery/references/release-window.md) と、[同じ手戻りが続いた場合](nwiizo-change-boundaries/references/shipping-rule.md) を例に、改善の対象が変わる条件を示します。

### Domain and Teams

| スキル | 使いどころ | 依頼例 |
| --- | --- | --- |
| [nwiizo-domain-events](nwiizo-domain-events/) | 業務で起きた事実から状態遷移と不変条件を整理する | 取消と発送が同時に起きたらどうするか |
| [nwiizo-team-interactions](nwiizo-team-interactions/) | チーム間の共同作業や支援の方法を選ぶ | いつ技術支援を終え、何をサービスとして提供するか |
| [nwiizo-knowledge-transfer](nwiizo-knowledge-transfer/) | 次の担当者が独力で判断できるか確かめる | 手順書を渡した後にどんな引き継ぎ演習をするか |

### Changing Existing Systems

| スキル | 使いどころ | 依頼例 |
| --- | --- | --- |
| [nwiizo-decision-history](nwiizo-decision-history/) | 過去の決定の根拠と、それを前提にした判断をたどる | 再試行の上限はなぜ1回で、変えるとどこに影響するか |
| [nwiizo-debt-priority](nwiizo-debt-priority/) | 変更時の負担と改修費用から返済順を決める | 次の四半期までにどの改修の費用を回収できるか |
| [nwiizo-test-portfolio](nwiizo-test-portfolio/) | 防ぐ失敗に合わせてテストの層や重複を見直す | CIは重いのになぜ競合を見逃すのか |
| [nwiizo-replacement-check](nwiizo-replacement-check/) | 実装を入れ替えても守る振る舞いを検証する | 計算結果が同じなら新しい料金計算に切り替えられるか |
| [nwiizo-contract-migration](nwiizo-contract-migration/) | 新旧の利用者が混在する間の移行順と互換性を決める | 旧レジが残る間に伝票の税率欄を複数に変えられるか |
| [nwiizo-safe-removal](nwiizo-safe-removal/) | 隠れた依存先を探し、旧経路を廃止できるか決める | 先週の利用が0件だった旧APIを消せるか |

### Performance and Operations

| スキル | 使いどころ | 依頼例 |
| --- | --- | --- |
| [nwiizo-profile-optimization](nwiizo-profile-optimization/) | CPUの削減余地を見積もり、改善候補を選ぶ | 幅の広い処理から手を付ければp99も下がるか |
| [nwiizo-performance-regression](nwiizo-performance-regression/) | 性能悪化の始点、影響範囲、修正後の回復を調べる | 配布後に遅くなったのは重い要求が増えたからか |
| [nwiizo-backpressure](nwiizo-backpressure/) | 実行時の流入量と処理能力から滞留と流量制御を考える | 急増時に仕事を失わず受け付けられるか |
| [nwiizo-root-cause](nwiizo-root-cause/) | 障害の説明を反例と照合し、再発防止につなげる | 再起動で直る障害の原因をどう確かめるか |

夜間の帳票だけが遅い場合、どの条件で遅くなるかを絞るには `nwiizo-performance-regression`、DB更新を原因とみなして恒久対策を決めてよいかの検討には `nwiizo-root-cause` が使えます。[性能調査の依頼例と比較結果](../docs/evaluations/performance-prompts.md) では、短い指示で足りた例と、手順に書いても見落とした点を紹介します。

### Agent Workflows

| スキル | 使いどころ | 依頼例 |
| --- | --- | --- |
| [nwiizo-agent-context](nwiizo-agent-context/) | 毎回渡す指示と必要なときに読む資料を整理する | 古い実装例を使ってしまうのを防ぐには何をどこに書くか |
| [nwiizo-agent-autonomy](nwiizo-agent-autonomy/) | 操作の影響と検証手段から任せる範囲を決める | 下書きと通知のどこまで自動化できるか |
| [nwiizo-agent-loop](nwiizo-agent-loop/) | 自動修正を続ける条件と中断・再開の方法を決める | 夜間の修正をどこまで任せ、何が起きたら止めるか |
| [nwiizo-parallel-work](nwiizo-parallel-work/) | 依存する成果物、分担、合流順を決める | APIの変更とクライアントの改修をいつから並行できるか |

### AI Evaluations

| スキル | 使いどころ | 依頼例 |
| --- | --- | --- |
| [nwiizo-trace-analysis](nwiizo-trace-analysis/) | 実行記録から失敗を分類し、先に直す問題を選ぶ | 誤回答の原因は検索か、資料の読み違いか |
| [nwiizo-eval-sampling](nwiizo-eval-sampling/) | 代表性のある標本と珍しい失敗の探索を分ける | 月100件の目視確認をどう配分するか |
| [nwiizo-judge-calibration](nwiizo-judge-calibration/) | 人の判定と照合し、自動採点を使える範囲を決める | 人と95%一致する判定器でも見逃す失敗はあるか |
| [nwiizo-rag-eval](nwiizo-rag-eval/) | 根拠資料が検索から回答に届いたかを段階別に測る | 検索件数を増やすと例外規定も回答に反映されるか |
| [nwiizo-conversation-eval](nwiizo-conversation-eval/) | 会話中の訂正や撤回と実際の結果を照合する | 日時を訂正しても予約人数は保持されたか |
| [nwiizo-tool-eval](nwiizo-tool-eval/) | ツールの選択、引数、実行結果、解釈を採点する | 受付番号を受け取って完了と答えたらどう判定するか |
| [nwiizo-model-routing](nwiizo-model-routing/) | モデルの振り分けによる費用と品質の変化を測る | どの回答だけを上位モデルでやり直すか |
| [nwiizo-eval-drift](nwiizo-eval-drift/) | 入力構成、生成品質、判定基準の変化を切り分ける | 固定テストは同じなのになぜ本番の合格率が下がったか |

一件の作業の範囲は [define-agent-task](define-agent-task/)、修正前後の比較は [evaluate-agent-change](evaluate-agent-change/) にまとめています。[使い分けの確認例](../docs/evaluations/skill-selection.md) と [本文の有無による回答の比較](../docs/evaluations/skill-comparison/README.md) を別々に確認できます。

### Principles, Goals and Evidence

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

## Sources

手順と例はこのワークスペース向けに作成しました。次の資料を、判断の目的に合わせて組み合わせています。

- Leigh Griffin『Build High Value Software Systems』第2、3、5〜15章から、価値の流れ、負債、テスト、滞留、原因分析、知識の共有を取り上げました。
- Susanne Kaiser『Architecture for Flow』第1〜10章から、ウォードリーマップ、業務上の出来事、ドメインの境界、チームの連携方法を結び付けました。
- Shreya Shankar、Hamel Husain『Evals for AI Engineers』第3〜12章から、失敗の分類、判定基準、検索・会話・ツールの評価、運用後の変化を取り上げました。
- Addy Osmani『Agentic Engineering』第2、4〜16、18章から、指示の置き場所、任せる範囲、分担、検証の独立性、再開に必要な記録を選びました。
- Chad Fowler『Regenerative Software』第1〜8章を参考に、実装の寿命を超えて残す判断、振る舞いの検証、段階的な廃止を整理しました。
- Brendan Gregg の [Performance Prompts](https://www.brendangregg.com/blog/2026-12-29/performance-prompts.html) と関連資料を基に、性能の改善候補を選ぶ手順と、悪化を調べる手順を分けました。

[追加方法](../README.md#adding-a-project) · [Harnesses](../harnesses/) · [Docs](../docs/)
