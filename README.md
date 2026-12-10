# kago-cli

kago-cli is a command-line tool for the B-Cart (Bカート) API V1. The command is `kago`.

It fetches orders, products, stock, members, and other data, and writes them as JSON or CSV. Every update, create, and delete operation that the API supports is also available through `kago`. The repository includes skills that let AI agents such as Codex and Claude Code run `kago`.

The command output, help text, and agent skills are in Japanese, because B-Cart is a Japanese service.

## About the author

kago-cli is a personal project by y0n0zawa. It is not affiliated with Dai Inc. (株式会社Dai), the company that runs B-Cart. Dai Inc. does not provide or support kago-cli, so do not contact Dai Inc. about it.

## What kago does

| Command | What it does |
| --- | --- |
| `kago resources` | Shows the resource names and the operations and scopes available for each resource |
| `kago list` | Fetches a list (GET) |
| `kago get` | Fetches one record (GET) |
| `kago update` | Updates one record (PATCH) |
| `kago update-many` | Updates several records at once (PATCH) |
| `kago create` | Creates records (POST) |
| `kago delete` | Deletes one record (DELETE) |
| `kago auth login` | Saves an access token in the OS keyring |
| `kago auth status` | Shows whether the saved token can connect to the API |
| `kago auth logout` | Deletes the token from the keyring |

The operations available for each resource follow the API. For example, orders (`orders`) cannot be created, and only `webhooks` and `script_tags` can be deleted. If you request an operation the API does not have, `kago` stops without sending anything.

## Installation

### Windows

1. Download the zip for your PC from [Releases](https://github.com/y0n0zawa/kago-cli/releases).
   - x64 PC: `kago-cli-<version>-x86_64-pc-windows-msvc.zip`
   - Windows on ARM PC: `kago-cli-<version>-aarch64-pc-windows-msvc.zip`

   The system type appears under Settings > System > About. Choose aarch64 for an ARM-based processor and x86_64 for an x64-based processor.
2. Extract the zip.
3. Open PowerShell and run the following commands to create a folder for `kago.exe` and add it to PATH.

   ```powershell
   New-Item -ItemType Directory -Force "$env:USERPROFILE\bin"
   [Environment]::SetEnvironmentVariable("Path", [Environment]::GetEnvironmentVariable("Path", "User") + ";$env:USERPROFILE\bin", "User")
   ```

4. Move `kago.exe` from the extracted folder to `%USERPROFILE%\bin`.
5. Reopen PowerShell and the Codex app, then run `kago --version`. If it prints the version, the installation is complete.

### macOS and Linux

1. Download the tar.gz for your machine from [Releases](https://github.com/y0n0zawa/kago-cli/releases). Use `aarch64-apple-darwin` for Apple silicon Macs and `x86_64-apple-darwin` for Intel Macs.
2. Move the extracted `kago` to a folder on PATH, such as `/usr/local/bin`.
3. If macOS says the app cannot be opened because the developer cannot be verified, run `xattr -d com.apple.quarantine /usr/local/bin/kago`.

### Build from source

With Rust 1.100 or later installed, you can also install it with this command.

```
cargo install --git https://github.com/y0n0zawa/kago-cli
```

## Issue an access token

`kago` connects to the API with the access token of a B-Cart private app. Issue a token as follows.

1. In the B-Cart admin, open 各種設定 (Settings) > 外部連携 (Integrations) > Bカートアプリストア アカウント管理 (App Store account).
2. Log in to B-Cart Developer.
3. In プライベートアプリ管理 (Private apps), choose 作成 (Create) to create a private app. Choose the scopes the app is allowed to use when you create it.
4. Copy the access token that appears. The token is shown only once, when the app is created.

Choose scopes as follows.

- To read data only, add only the scopes that end in `-read`, such as `orders-read` and `products-read`. Without a `-write` scope, the API rejects write commands even when they run with `--yes`.
- `kago auth status` fetches the account information, so add `user-read`.
- `kago resources` shows the scope each resource needs.

## Save the token

A person runs the following command to save the token. Do not give the token to an AI agent.

```
kago auth login
```

Paste the token and press Enter. The input is not shown on the screen. `kago` saves the token in the OS keyring (Credential Manager on Windows, Keychain on macOS).

After saving it, check the connection with the following command. If it shows the company name and the site URL, the connection works.

```
kago auth status
```

To delete the token, run `kago auth logout`.

Where the keyring is not available, set the token in the `KAGO_TOKEN` environment variable. When `KAGO_TOKEN` is set, `kago` uses it before the keyring. `kago` never writes the token to the screen or to a file.

## Read data

### Filter orders by date and write a CSV that Excel can open

The following command fetches all orders from November 2026 and writes them to `orders-2026-11.csv`.

```
kago list orders --param "ordered_at__gte=2026-11-01 00:00:00" --param "ordered_at__lt=2026-12-01 00:00:00" --all --format csv --bom --out orders-2026-11.csv
```

- `--param` is a filter condition in the form `KEY=VALUE`. You can give it any number of times.
- With `--all`, `kago` keeps fetching 100 records at a time and writes every record that matches.
- With `--bom`, Japanese text does not get garbled when the file is opened in Excel.
- `--out` is the output file. Redirecting with `>` in PowerShell can change the encoding, so use `--out`.

### Fetch products

```
kago list products --limit 10
kago get products 12
kago list products --param "category_id=3" --fields "id,main_no,name" --all --format csv --bom --out products.csv
```

With `--fields`, only the given fields are fetched.

### Fetch stock

```
kago list product_stock --all --format csv --bom --out stock.csv
kago get product_stock AK-M
```

A single stock record (`product_stock`) is identified by its product number (`product_no`) instead of an id.

### Filter conditions

Write B-Cart API filter conditions in `--param` as they are. `kago` URL-encodes the values before sending them.

| Example | Meaning |
| --- | --- |
| `status=完了` | `status` is 完了 (completed) |
| `ordered_at__gte=2026-11-01 00:00:00` | `ordered_at` is on or after 2026-11-01 00:00:00 |
| `ordered_at__lt=2026-12-01 00:00:00` | `ordered_at` is before 2026-12-01 00:00:00 |
| `ids=1,2,3` | The id is 1, 2, or 3 |
| `customs[6]=x` | Custom field 6 is x |
| `order_products__product_no=AK-M` | Orders that include product AK-M |

The full list of conditions is in the [B-Cart API documentation](https://docs.api.bcart.jp/).

The API ignores conditions that do not exist instead of returning an error. If you misspell a condition name, you get unfiltered results. If adding a condition does not change the number of records, check the condition name.

### Output formats

| `--format` | Output |
| --- | --- |
| `json` (default) | The API response as it is. With `--all`, all records are combined as `{"orders": [...]}`. |
| `ndjson` | One JSON record per line. |
| `csv` | One record per line. The columns are the fields of all records, in the order they first appear. Nested values become JSON strings. |

Without `--limit` or `--all`, the API returns only 20 records. When more records remain, `kago` shows the total count and how to use `--all`.

## Change data

The write commands have been tested only against a mock server. They have not yet been run with `--yes` against a real B-Cart shop. Try them on a test shop or on data that is safe to change before you rely on them.

To keep a mistaken run from changing B-Cart data, the write commands (`update`, `update-many`, `create`, `delete`) stop at three points.

1. If the token has no `-write` scope, the API rejects the write.
2. Without `--yes`, `kago` only shows what it would send (method, URL, and body) and sends nothing. It does not even read the token.
3. After you check what it shows, run the same command with `--yes`, and `kago` sends it to the API.

For example, to set the stock of product AK-M to 50, save the body to `stock.json` in UTF-8.

```json
{"stock": 50}
```

First run it without `--yes`.

```
kago update product_stock AK-M --data "@stock.json"
```

`kago` shows what it would send and exits without sending anything.

```json
{
  "dry_run": true,
  "method": "PATCH",
  "url": "https://api.bcart.jp/api/v1/product_stock/AK-M",
  "body": {
    "stock": 50
  }
}
```

If it is correct, run it with `--yes`.

```
kago update product_stock AK-M --data "@stock.json" --yes
```

`--data` takes a JSON string, `@filename`, or `-` (standard input). PowerShell can strip the quotes from JSON written directly in a command. Save the JSON to a file and pass it in double quotes, as in `--data "@filename"`. In PowerShell, an argument that starts with `@` causes an error unless it is in double quotes.

The body depends on the command.

| Command | Body |
| --- | --- |
| `update` | An object with only the fields to change. Example: `{"stock": 50}` |
| `update-many` | `{"<resource>": [{"id": 1, ...}, {"id": 2, ...}]}`. For `product_stock`, write `product_no` instead of `id`. |
| `create` | For most resources, `{"<resource>": [{...}]}`. For `webhooks`, a single object. |
| `delete` | No body. |

## Rate limits

The B-Cart API accepts up to 300 requests per 300 seconds per token. Beyond that, access is blocked for 300 seconds.

When the API returns HTTP 429, `kago` waits for the number of seconds in the Retry-After header (up to 300 seconds) and retries up to 3 times. While waiting, it shows how many seconds it will wait. Fetching many records with `--all` can include such waits.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Success. Also 0 when the command only showed what it would send because `--yes` was not given. |
| 2 | The arguments or input are invalid. Nothing was sent. |
| 3 | There is no token, or the API rejected authentication. |
| 4 | The API returned an error. |
| 5 | Could not connect to the API. |

## Environment variables

| Variable | Description |
| --- | --- |
| `KAGO_TOKEN` | The access token. Used before the keyring. |
| `KAGO_API_URL` | The API URL. The default is `https://api.bcart.jp/api/v1`. |
| `KAGO_NO_KEYRING` | When set to a non-empty value, `kago` does not use the keyring. |

## Let AI agents use kago

`skills/` contains two skills for AI agents.

| Skill | What the agent does |
| --- | --- |
| `skills/kago-read` | Reads data. It never runs write commands. |
| `skills/kago-write` | Shows a person what it would send, gets approval in the chat, and then runs the command with `--yes`. |

Copy each skill folder to the following location.

- Codex: `~/.agents/skills/` (`%USERPROFILE%\.agents\skills\` on Windows)
- Claude Code: `~/.claude/skills/`

To let an AI agent only read data, for example in a training session, copy only `kago-read` and give the token only `-read` scopes.

### Codex sandbox

Codex runs commands in a sandbox. On Windows, the sandbox runs them as a separate Windows user, so `kago` cannot read the token that you saved with `kago auth login`, and it reports that no token is set. The `kago-read` skill tells the agent to run `kago` outside the sandbox.

To let Codex run the read commands (`kago list`, `kago get`, `kago resources`, and `kago auth status`) outside the sandbox without asking each time, copy `codex/rules/kago-read.rules` to `~/.codex/rules/` (`%USERPROFILE%\.codex\rules\` on Windows) and restart Codex. The write commands are not in the rules, so Codex still asks before it runs them.

## Release process

This section is for kago-cli developers publishing a new version.

1. Bump `version` in `Cargo.toml` and commit.
2. Create a version tag and push it.

   ```
   git tag v0.2.0
   git push origin v0.2.0
   ```

3. The release workflow in GitHub Actions builds `kago` for each OS. It then creates a GitHub release and attaches the zip and tar.gz files and `SHA256SUMS.txt`.

The release workflow fails if the tag does not match `version` in `Cargo.toml`. Running the release workflow manually only builds and uploads the artifacts. It does not create a release.

## License

MIT License. See [LICENSE](LICENSE) for details.
