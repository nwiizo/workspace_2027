# Docs

このワークスペースで何度も使う判断基準と、その根拠になったケースをまとめます。個々のプロジェクトの起動方法やテスト手順は、そのプロジェクトの README に置きます。

| ガイド | 読む場面 | 使うスキル |
| --- | --- | --- |
| [Agent Tasks](agent-tasks/) | エージェントにどこまで任せ、何を見て作業完了とするか決めたい | [define-agent-task](../skills/define-agent-task/SKILL.md) |
| [Evaluations](evaluations/) | 失敗を再現し、変更の効果と残るリスクを確かめたい | [evaluate-agent-change](../skills/evaluate-agent-change/SKILL.md) |

## Where to Put a Lesson

| 次に必要になるもの | 残す場所 | 例 |
| --- | --- | --- |
| 判断の理由 | このガイド | 目次に載っているだけでスキルを使えると言えるか |
| 担当者ごとの権限や引き継ぎ | [Agents](../agents/) | レビュー担当は差分を読み、確認できなかったことも伝える |
| 何度も使う作業手順 | [Skills](../skills/) | 新しいスキルを作り、目次に加える |
| 自動で確かめられる条件 | [Harnesses](../harnesses/) | ステージしたファイルにスキルの入口があるか確認する |

## Sources

作業例と検査はこのリポジトリ用に作りました。考え方は次の2冊を参考にしています。

- Addy Osmani 著 [Agentic Engineering](https://learning.oreilly.com/library/view/agentic-engineering/0642572392291/) の第5、6、12、13章を参考に、作業の目的、手順をスキルにする判断、停止条件、検証の根拠を整理しました。
- Shreya Shankar、Hamel Husain 著 [Evals for AI Engineers](https://learning.oreilly.com/library/view/evals-for-ai/9798341660717/) の第3、5、8、9章を参考に、失敗の分類、評価器の検証、ツール実行の切り分け、回帰テストを整理しました。

[ワークスペースの目次](../README.md)
