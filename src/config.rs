pub const APP_ID: &str = "org.flash.Editor";
pub const APP_NAME: &str = "Flash";
pub static VERSION: &str = "1.0.0";
pub static GETTEXT_PACKAGE: &str = "flash";
#[allow(dead_code)]
pub static LOCALEDIR: &str = "share/locale";
#[allow(dead_code)]
pub static PKGDATADIR: &str = "share/flash";
pub static PROFILE: &str = "";
#[cfg(windows)]
pub const WIN32_APP_USER_MODEL_ID: &str = "Flash.Editor.v4";

pub fn is_development_build() -> bool {
    PROFILE == "Devel"
}
