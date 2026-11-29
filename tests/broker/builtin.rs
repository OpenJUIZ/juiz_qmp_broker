//! qmp ブローカーを組み込み (register_builtin_cabi_broker(juiz_qmp_broker::broker_entry)) で使うテスト (juiz#63)
//!
//! 中身はブローカー共通のスイート (juiz_broker_suite::remote、juiz#522)。
//! - 同じプロセス内: プラグインを読み込まない設定でも qmp のブローカー / ブローカープロキシが使える。
//! - プラグインも読み込む設定: 二重登録のエラーにならず、プラグインのほうが使われる。
//!
//! juiz コマンドに組み込んだ qmp を相手にする別プロセスの確かめ (builtin_between_processes) は、
//! このリポジトリのコードでなく juiz の中のものを試すことになるので、ここではしない
//! (juiz は qmp を外す、juiz#662)。別プロセスは api がプラグインで確かめる。
//!
//! 組み込みの登録はプロセス全体に効き、api などプラグインを読むテストと同じバイナリで走る (juiz#523)。
//! 両方あるときはプラグインのほうが使われる (builtin_with_plugin_uses_plugin) ので、そちらの確かめは変わらない。

use crate::common::*;
use juiz_core::env_logger;
use juiz_core::prelude::*;

#[test]
fn builtin_in_same_process() -> JuizResult<()> {
    let _ = env_logger::try_init();
    remote::builtin_in_same_process(&QMP)
}

#[test]
fn builtin_with_plugin_uses_plugin() -> JuizResult<()> {
    let _ = env_logger::try_init();
    remote::builtin_with_plugin(&QMP)
}
