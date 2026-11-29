//! クライアントが接続を閉じたとき、サーバーが切断を ERROR にしないことのテスト (juiz#276)
//!
//! juiz コマンドでこのリポジトリの qmp ブローカー (プラグイン) を持つサーバーを起動し、
//! テストの中の qmp のクライアントで `process list` を読んでからクライアントを落とす。
//! クライアントは落ちるときに接続を明示的に閉じる (CLI が終わるときと同じ) ので、サーバーは
//! アイドルタイムアウト (クライアントの既定は 30 秒) を待たずに「閉じられた」と記録する。
//!
//! juiz の中では juiz コマンドの CLI をクライアントにしていたが、ここではこのリポジトリの
//! クライアントを試すため、テストの中で作る (juiz の CLI は juiz#662 で qmp を持たなくなる)。
//!
//! juiz コマンドは JUIZ_BROKER_SUITE_TARGET_DIR にビルドされている前提 (scripts/test.sh がする)。

use std::collections::HashMap;
use std::time::{Duration, Instant};

use juiz_core::CRUDBrokerProxy;

use crate::common::*;

const SERVER_PORT: i64 = 5024;

#[test]
fn client_disconnect_is_not_logged_as_error() {
    let log = std::env::temp_dir().join(format!(
        "qmp_disconnect_test_server_{}.log",
        std::process::id()
    ));
    let mut server = QMP.spawn_server_with_log(SERVER_PORT, 8040, true, Some(&log));
    let name = format!("127.0.0.1:{SERVER_PORT}");

    // サーバーの起動を待つ。起動前は接続か読み込みが失敗する
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        if let Some(status) = server.0.try_wait().unwrap() {
            panic!("juiz server exited ({status})");
        }
        let listed = proxy(&juiz_core::prelude::jvalue!({ "name": name }))
            .and_then(|p| p.read("process", "list", HashMap::new()))
            .and_then(|c| c.extract_value())
            .map(|v| v.to_string());
        // ここでクライアントは落ち、接続を閉じる
        match listed {
            Ok(text) if text.contains("inc0") => break,
            other => assert!(Instant::now() < deadline, "process list failed: {other:?}"),
        }
        std::thread::sleep(Duration::from_millis(200));
    }

    // 接続を閉じた知らせが届けば、アイドルタイムアウトより十分早く記録される
    let deadline = Instant::now() + Duration::from_secs(10);
    let text = loop {
        let text = std::fs::read_to_string(&log).unwrap_or_default();
        if text.contains("closed by peer") || Instant::now() > deadline {
            break text;
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    drop(server);
    let _ = std::fs::remove_file(&log);
    assert!(text.contains("closed by peer"), "server log:\n{text}");
    assert!(!text.contains("accept_bi() error"), "server log:\n{text}");
}
