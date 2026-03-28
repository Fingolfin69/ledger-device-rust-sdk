use ledger_secure_sdk_sys::{bolos_err_t, cx_curve_e};

pub type HDKeyDeriveAuth = u8;

pub const HDKEY_DERIVE_AUTH_256K1: HDKeyDeriveAuth = 0x01;
pub const HDKEY_DERIVE_AUTH_256R1: HDKeyDeriveAuth = 0x02;
pub const HDKEY_DERIVE_AUTH_ED25519: HDKeyDeriveAuth = 0x04;
pub const HDKEY_DERIVE_AUTH_SLIP21: HDKeyDeriveAuth = 0x08;
pub const HDKEY_DERIVE_AUTH_BLS12381G1: HDKeyDeriveAuth = 0x10;
pub const HDKEY_DERIVE_AUTH_BLS12377G1: HDKeyDeriveAuth = 0x20;
pub const HDKEY_DERIVE_AUTH_ZIP32: HDKeyDeriveAuth = 0x40;

pub type HDKeyDeriveModeValue = u8;

pub const HDKEY_DERIVE_MODE_NORMAL: HDKeyDeriveModeValue = 0x00;
pub const HDKEY_DERIVE_MODE_ED25519_SLIP10: HDKeyDeriveModeValue = 0x01;
pub const HDKEY_DERIVE_MODE_SLIP21: HDKeyDeriveModeValue = 0x02;
pub const HDKEY_DERIVE_MODE_RESERVED: HDKeyDeriveModeValue = 0x04;
pub const HDKEY_DERIVE_MODE_BLS12377_ALEO: HDKeyDeriveModeValue = 0x08;
pub const HDKEY_DERIVE_MODE_ZIP32_SAPLING: HDKeyDeriveModeValue = 0x10;
pub const HDKEY_DERIVE_MODE_ZIP32_ORCHARD: HDKeyDeriveModeValue = 0x20;
pub const HDKEY_DERIVE_MODE_ZIP32_REGISTERED: HDKeyDeriveModeValue = 0x40;

unsafe extern "C" {
    pub fn sys_hdkey_derive(
        derivation_mode: HDKeyDeriveModeValue,
        curve: cx_curve_e,
        path: *const u32,
        path_len: usize,
        private_key: *mut u8,
        private_key_len: usize,
        chain_code: *mut u8,
        chain_code_len: usize,
        seed: *mut u8,
        seed_len: usize,
    ) -> bolos_err_t;
}
