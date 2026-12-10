use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

use crate::output::Format;

/// Bカートの API を操作する CLI
#[derive(Parser)]
#[command(name = "kago", version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// リソースの一覧と、それぞれで使える操作・スコープを表示する
    Resources {
        #[arg(long, value_enum, default_value_t = ResourcesFormat::Table)]
        format: ResourcesFormat,
    },
    /// リソースの一覧を取得する
    List(ListArgs),
    /// 1 件を取得する
    Get {
        /// リソース名（kago resources で表示される name）
        resource: String,
        /// 対象の id。product_stock では品番（product_no）。user では指定しない
        key: Option<String>,
    },
    /// 1 件を更新する。--yes を付けたときだけ送信する
    Update {
        /// リソース名（kago resources で表示される name）
        resource: String,
        /// 対象の id。product_stock では品番（product_no）
        key: String,
        #[command(flatten)]
        write: WriteArgs,
    },
    /// 複数件をまとめて更新する。--yes を付けたときだけ送信する
    UpdateMany {
        /// リソース名（kago resources で表示される name）
        resource: String,
        #[command(flatten)]
        write: WriteArgs,
    },
    /// 登録する。--yes を付けたときだけ送信する
    Create {
        /// リソース名（kago resources で表示される name）
        resource: String,
        #[command(flatten)]
        write: WriteArgs,
    },
    /// 1 件を削除する。--yes を付けたときだけ送信する
    Delete {
        /// リソース名（kago resources で表示される name）
        resource: String,
        /// 対象の id
        key: String,
        /// 表示した内容のとおりに送信する。付けないと送る内容を表示するだけで、何も送らない
        #[arg(long)]
        yes: bool,
    },
    /// トークンを保存・確認・削除する
    Auth {
        #[command(subcommand)]
        command: AuthCommand,
    },
}

#[derive(Args)]
pub struct WriteArgs {
    /// 送る本文の JSON。@ファイル名 でファイルから、- で標準入力から読む
    #[arg(long, value_name = "JSON|@FILE|-")]
    pub data: String,
    /// 表示した内容のとおりに送信する。付けないと送る内容を表示するだけで、何も送らない
    #[arg(long)]
    pub yes: bool,
}

#[derive(Subcommand)]
pub enum AuthCommand {
    /// トークンを OS のキーリングに保存する
    Login {
        /// トークンを画面で入力する代わりに、標準入力から読む
        #[arg(long)]
        token_stdin: bool,
    },
    /// トークンでアカウント情報を取得し、接続できるかを表示する
    Status,
    /// キーリングに保存したトークンを削除する
    Logout,
}

#[derive(Args)]
pub struct ListArgs {
    /// リソース名（kago resources で表示される name）
    pub resource: String,
    /// 絞り込みの条件。何度でも指定できる（例: --param "status=完了"）
    #[arg(long = "param", value_name = "KEY=VALUE")]
    pub params: Vec<String>,
    /// 取得する件数（1〜100）。指定しないと API の既定の 20 件
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=100), conflicts_with = "all")]
    pub limit: Option<u32>,
    /// 先頭から飛ばす件数
    #[arg(long, conflicts_with = "all")]
    pub offset: Option<u64>,
    /// 100 件ずつ続けて取得し、すべての件を出力する
    #[arg(long)]
    pub all: bool,
    /// 出力する項目をカンマ区切りで指定する（例: --fields id,code）
    #[arg(long, value_name = "a,b")]
    pub fields: Option<String>,
    /// 出力の形式
    #[arg(long, value_enum, default_value_t = Format::Json)]
    pub format: Format,
    /// CSV の先頭に BOM を付ける。Excel で文字化けしないようにするとき
    #[arg(long)]
    pub bom: bool,
    /// 標準出力の代わりにファイルへ書き出す
    #[arg(long, value_name = "FILE")]
    pub out: Option<PathBuf>,
}

#[derive(Clone, Copy, ValueEnum)]
pub enum ResourcesFormat {
    Table,
    Json,
}
