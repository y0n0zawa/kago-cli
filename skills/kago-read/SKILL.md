---
name: kago-read
description: kago コマンドで Bカートのデータ（受注・商品・在庫・会員など）を読み取り、一覧・1 件の取得、絞り込み、CSV への書き出しを行う。Bカートのデータの確認や集計、Excel 用の CSV の作成を頼まれたときに使う。データの変更はしない。
---

# Bカートのデータを kago で読み取る

`kago` は Bカートの API を操作するコマンドです。このスキルでは、データを読み取るコマンドだけを使います。

## 守ること

- 実行するコマンドは `kago resources`、`kago list`、`kago get`、`kago auth status` に限る。
- `kago update`、`kago update-many`、`kago create`、`kago delete`、`kago auth login`、`kago auth logout` は実行しない。`--yes` を付けない実行も含めて、実行しない。データの変更を頼まれたら、このスキルではデータを変更できないと人に伝える。
- アクセストークンを表示しない。人にトークンを質問しない。チャットにトークンを貼らせない。環境変数 `KAGO_TOKEN` の値を表示するコマンドも実行しない。
- `kago` が終了コード 3 で終わったときは、トークンがないか、トークンのスコープが足りない。人に「PowerShell で `kago auth login` を実行してトークンを保存してください」と伝えて待つ。

## 手順

1. リソースの名前がわからないときは、`kago resources` を実行して `name` 列を確認する。
2. 項目の名前がわからないときは、`kago list <リソース名> --limit 1` で 1 件を取得し、JSON のキーを確認する。
3. 一覧を取得する。

   ```
   kago list orders --param "status=完了" --param "ordered_at__gte=2026-11-01 00:00:00" --all
   ```

4. 1 件を取得する。`product_stock` は品番、`user` はキーなしで指定する。

   ```
   kago get orders 128
   kago get product_stock AK-M
   kago get user
   ```

## 絞り込みと件数

- 条件は `--param "KEY=VALUE"` で指定する。何度でも指定できる。`KEY=VALUE` の全体を、いつも `"` で囲む。
- 比較は `__gte`（以上）、`__gt`（より大きい）、`__lte`（以下）、`__lt`（より小さい）、`__ne`（等しくない）、`__in`（カンマ区切りのいずれか）をキーの後ろに付ける。例: `ordered_at__lt=2026-12-01 00:00:00`
- カスタム項目は `customs[6]=x`、受注商品の項目で受注を絞り込むときは `order_products__product_no=AK-M` と書く。
- API は、存在しない条件をエラーにせず無視し、絞り込まない結果を返す。条件を付けたのに件数が絞り込む前と同じときは、キーの綴りを疑う。条件の名前は推測せず、API ドキュメントで確認する。
- `limit`・`offset`・`fields` は `--param` に書かず、`--limit`・`--offset`・`--fields` で指定する。
- `--limit` も `--all` も付けないと、20 件だけが返る。すべて必要なときは `--all` を付ける。`kago` が「全 N 件のうち M 件」と表示したら、残りがある。

## 書き出し

- Excel で開く CSV は `--format csv --bom --out ファイル名.csv` で書き出す。`>` で書き出さない。PowerShell の `>` は文字コードを変えるため、日本語が文字化けする。
- 1 行 1 件の JSON が必要なときは `--format ndjson` を使う。
- 必要な項目だけにするときは `--fields "id,code,ordered_at"` のように、`"` で囲んで指定する。PowerShell では、囲まないとカンマで引数が分かれる。

## 終了コード

| コード | 意味と対応 |
| --- | --- |
| 0 | 成功 |
| 2 | 引数の誤り。何も送信していない。エラーの文を読んでコマンドを修正する |
| 3 | トークンがないか、スコープが足りない。人に `kago auth login` の実行を依頼する |
| 4 | API のエラー。エラーの文を人に示す |
| 5 | 接続できない。ネットワークを人に確認してもらう |
