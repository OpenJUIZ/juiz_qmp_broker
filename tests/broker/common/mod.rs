//! qmp ブローカーのテストで共通に使うもの
//!
//! 確認の中身はブローカー共通のスイート juiz_broker_suite にある (juiz#522)。
//! ここでは qmp を [`QMP`] として渡す。ポートは juiz の中で走らせていたときと同じ番号。
#![allow(dead_code, unused_imports)]

pub use juiz_broker_suite::fixture::target_dir;
pub use juiz_broker_suite::remote::{self, RemoteBroker, ServerProcess};

use juiz_core::cabi::CabiBrokerProxy;
use juiz_core::prelude::*;

/// 組み込みにする (rlib としてリンクした入口を登録する、docs/spec/broker-plugin-abi.md §6.4 の 2)。
/// 何度呼んでも 1 度だけ登録する
pub fn register() {
    static REGISTER: std::sync::Once = std::sync::Once::new();
    REGISTER.call_once(|| juiz_core::register_builtin_cabi_broker(juiz_qmp_broker::broker_entry));
}

/// qmp のサーバーに繋ぐ CRUD のクライアント (System を通さずに呼ぶとき)
pub fn proxy(manifest: &Value) -> JuizResult<CabiBrokerProxy> {
    let mut m = manifest.clone();
    m["type_name"] = jvalue!("qmp");
    CabiBrokerProxy::from_entry_fn(juiz_qmp_broker::broker_entry, &m)
}

pub const QMP: RemoteBroker = RemoteBroker {
    type_name: "qmp",
    plugin_name: "juiz_qmp_broker",
    port_offset: 0,
    register,
    new_crud_proxy: |manifest| Ok(Box::new(proxy(manifest)?)),
    address: juiz_broker_suite::remote::host_port,
};
