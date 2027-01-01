---
name: add-workspace-project
description: workspace_2027 にプロジェクトを追加・移動するときに、置き場所を選び、目次を更新して Git の追跡対象と照合する。
---

# Add Workspace Project

リポジトリのルートで `README.md` の区分と既存のプロジェクトを確認する。たとえば「接続待ちを再現する」は Samples、「接続数ごとの待ち時間を比べる」は Labs に置く。利用者が置き場所を指定した場合はその指定に従う。

ツールを追加するときは、先に[独立リポジトリの扱い](../../.agents/rules/documentation.md#external-repositories)を確認する。独立したツールは公開 URL と用途を該当区分の `External Repositories` に載せ、下記の検査に進む。`workspace-check` は外部 URL の到達性を検査しないため、リンク先は別途確認する。

このリポジトリで管理するプロジェクトは次の手順で登録する。

1. 選んだ区分の README を読み、直下にプロジェクトをまとめる。スキルの入口には `SKILL.md` を使う。専用のテストや資料も同じ場所に置く。
2. 区分の README に、行頭から `| [名前](ディレクトリ名/) | 用途 |` の形式で1行を加える。移動時は旧区分の行と参照先も直す。新しい区分を設けた場合はルートの README にも同じ形式で追加する。
3. プロジェクトの検査を実行し、目次と追加ファイルを照合する。ステージする場合は今回の対象パスだけを指定する。既存のステージ状態を保つ場合は、一時インデックスを使う。

```sh
rtk proxy git diff --cached --check
rtk proxy cargo run --quiet --locked --offline --manifest-path harnesses/workspace-check/Cargo.toml
```

`workspace-check` はインデックスにある目次を読む。更新が反映されない場合は `rtk proxy git diff` と `rtk proxy git diff --cached` の両方を確認する。
