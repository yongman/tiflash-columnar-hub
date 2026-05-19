use std::sync::atomic::{AtomicPtr, Ordering};

use crate::{
    interfaces_ffi::{
        BaseBuffView, EngineStoreServerHelper, EngineStoreServerStatus, MsgPBType,
        RaftStoreProxyFFIHelper, RawCppStringPtr, RawVoidPtr, RAFT_STORE_PROXY_MAGIC_NUMBER,
        RAFT_STORE_PROXY_VERSION,
    },
    UnwrapExternCFunc,
};

static ENGINE_STORE_SERVER_HELPER_PTR: AtomicPtr<EngineStoreServerHelper> =
    AtomicPtr::new(std::ptr::null_mut());

pub fn init_engine_store_server_helper(ptr: *const u8) {
    ENGINE_STORE_SERVER_HELPER_PTR.store(ptr as *mut EngineStoreServerHelper, Ordering::Release);
}

pub fn get_engine_store_server_helper() -> &'static EngineStoreServerHelper {
    let ptr = ENGINE_STORE_SERVER_HELPER_PTR.load(Ordering::Acquire);
    assert!(!ptr.is_null());
    unsafe { &*(ptr as *const EngineStoreServerHelper) }
}

unsafe impl Sync for EngineStoreServerHelper {}

pub trait EngineStoreServerHelperExt {
    fn check(&self);
    fn set_proxy(&self, proxy: &mut RaftStoreProxyFFIHelper);
    fn handle_get_engine_store_server_status(&self) -> EngineStoreServerStatus;
    fn gen_cpp_string(&self, data: &[u8]) -> RawCppStringPtr;
    fn set_pb_msg_by_bytes(&self, type_: MsgPBType, ptr: RawVoidPtr, buff: BaseBuffView);
}

impl EngineStoreServerHelperExt for EngineStoreServerHelper {
    fn check(&self) {
        assert_eq!(self.magic_number, RAFT_STORE_PROXY_MAGIC_NUMBER);
        assert_eq!(self.version, RAFT_STORE_PROXY_VERSION);
    }

    fn set_proxy(&self, proxy: &mut RaftStoreProxyFFIHelper) {
        unsafe {
            self.fn_atomic_update_proxy.into_inner()(self.inner, proxy as *mut _);
        }
    }

    fn handle_get_engine_store_server_status(&self) -> EngineStoreServerStatus {
        unsafe { self.fn_handle_get_engine_store_server_status.into_inner()(self.inner) }
    }

    fn gen_cpp_string(&self, data: &[u8]) -> RawCppStringPtr {
        unsafe { self.fn_gen_cpp_string.into_inner()(data.into()).ptr.cast() }
    }

    fn set_pb_msg_by_bytes(&self, type_: MsgPBType, ptr: RawVoidPtr, buff: BaseBuffView) {
        unsafe {
            self.fn_set_pb_msg_by_bytes.into_inner()(type_, ptr, buff);
        }
    }
}
