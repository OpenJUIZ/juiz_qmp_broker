# juiz_qmp_broker

[JUIZ](https://github.com/OpenJUIZ/juiz) の QUIC (qmp) ブローカーです。QUIC で、別プロセス・別ホストの juiz を呼び出します。

ブローカーのプラグインの C ABI([docs/spec/broker-plugin-abi.md](https://github.com/OpenJUIZ/juiz/blob/main/docs/spec/broker-plugin-abi.md))で作ってあるので、読み込む juiz と違う rustc・違う版でビルドしたものでも使えます(ブローカーの ABI の版が同じなら)。

juiz の中にあった qmp ブローカー(`brokers/qmp_broker`)を移したものです(OpenJUIZ/juiz#659)。juiz に qmp が組み込まれているうちは、組み込みのほうが先に使われます。

## 入れ方

```sh
juiz broker install qmp
```

このリポジトリの [Releases](https://github.com/OpenJUIZ/juiz_qmp_broker/releases) から、その juiz が読める ABI の版とその OS・CPU のアーカイブを取り、sha256 を照合して `~/.juiz/brokers/qmp/<版>/` に置きます(`JUIZ_BROKER_HOME` で変えられます)。版を決めるときは `--version <版>`、手元のアーカイブは `--from <パス>` です。`juiz broker list` で入っているものが、`juiz broker remove qmp` で消せます。

| OS・CPU | アーカイブ |
|---|---|
| Linux x86_64 / arm64 | `juiz_broker-qmp-<版>-abi<N>-x86_64-unknown-linux-gnu.tar.gz` / `…-aarch64-unknown-linux-gnu.tar.gz` |
| macOS Intel / Apple シリコン | `…-x86_64-apple-darwin.tar.gz` / `…-aarch64-apple-darwin.tar.gz` |
| Windows x86_64 | `…-x86_64-pc-windows-msvc.zip` |

## 使い方

入れた後は、conf に `type_name: qmp` を書くだけで使えます(`plugins.broker_factories` は要りません)。

```yaml
brokers:
  - type_name: qmp
    name: qmp0
    port: 5001
```

繋ぐ側は `broker_proxies` / `subsystems` / `mastersystem` に `type_name: qmp`、`name: <host>:<port>` を書くか、ID `qmp://<host>:<port>` を使います(`juiz -s qmp://<host>:<port> process list` など)。

- 要求ごとに双方向ストリームを開き、要求のフレームを 1 つ書いて閉じ、応答のフレームを 1 つ読みます。フレームは IPC・Zenoh と同じ生バイトの形式(先頭が `JZF1`、[docs/spec/large-data.md](https://github.com/OpenJUIZ/juiz/blob/main/docs/spec/large-data.md) §3)で、画像は PNG にせず画素をそのまま送ります。0.0.26 より前の qmp(MessagePack)とは互換がありません。
- 1 回の要求・応答の大きさの上限は `max_frame_bytes`(既定 1 GiB)で変えられます。接続のアイドルタイムアウトは `idle_timeout`(秒)です。
- 証明書は起動のたびに作る自己署名のもので、クライアントは相手を検証しません。信頼できるネットワークの中で使ってください。
- 待ち受けのポートが使用中のときの扱い(`port_policy` など、juiz の [docs/spec/app-package.md](https://github.com/OpenJUIZ/juiz/blob/main/docs/spec/app-package.md) §16)は juiz の側がします。

自分で `System` を作る Rust のアプリケーションに組み込むときは、このクレートを git の依存で `default-features = false` にして、`setup()` の前に `juiz_core::register_builtin_cabi_broker(juiz_qmp_broker::broker_entry)` を呼んでください。

conf の `plugins.broker_factories.juiz_qmp_broker` でライブラリ(`libjuiz_qmp_broker.so` など)のあるディレクトリを書いて読むこともできます(組み込みより優先されます)。

## 版

版は juiz の版とそろえません。juiz と合わせるのはブローカーの ABI の版だけで、アーカイブの名前の `abi<N>` がそれです。`juiz broker install` は、その juiz が読める ABI の版のうちで一番新しいリリースを選びます。juiz の中で crates.io に出していた juiz_qmp_broker(0.4.0 まで)と番号が重ならないよう、0.5.0 から始めます。

## ビルドとテスト

```sh
cargo build --release                  # target/release/libjuiz_qmp_broker.so など
scripts/test.sh                        # テスト (ポート 5012〜5066・8032〜8069 などを使う)
scripts/package.sh x86_64-unknown-linux-gnu    # dist/ にアーカイブと .sha256
scripts/build-juiz.sh                  # 確かめの相手の juiz をビルドする (scripts/test.sh も同じものをビルドする)
scripts/check-install.sh dist/juiz_broker-qmp-*.tar.gz target/debug   # juiz broker install で入れて使えるか
```

テストはブローカー共通のスイート(juiz の `brokers/broker_suite`)を git の依存で使い、juiz コマンドと例のプラグインを相手にします。`scripts/test.sh` は `juiz-rev.txt` の rev の juiz を `.juiz/` に取ってきて、このリポジトリと同じ `target/debug` にビルドします(手元の juiz を使うときは `JUIZ_SRC=../juiz scripts/test.sh`)。juiz の rev を変えるときは、`Cargo.toml` の 3 か所の `rev` と `juiz-rev.txt` をそろえてください。

`check-install.sh` の相手の juiz は、qmp を組み込まずにビルドしたものにしてください(組み込みがあると、入れたものより組み込みが先に使われるため)。

ベンチ(720p・4K の画像の受け渡し、50 MB のモデルの取り出し):

```sh
cargo test --release --test broker -- bench:: --ignored --nocapture --test-threads=1
```

## 公開

`Cargo.toml` の `version` を上げてマージし、`v<版>` のタグを付けると、[release.yml](.github/workflows/release.yml) が 5 つのターゲットのアーカイブを作り、それぞれ `juiz broker install --from` で入れて使えることを確かめてから、タグのリリースに置きます。crates.io には出しません。

## ライセンス

MIT または Apache-2.0 のどちらか([LICENSE-MIT](LICENSE-MIT)・[LICENSE-APACHE](LICENSE-APACHE))。
