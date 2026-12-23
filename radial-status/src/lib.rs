//! Silverglass Radial Status: loads the native Phoenix avatar-render hook.

use sunbird::plugin::{native, ui};
use sunbird_sdk::Event;

#[derive(Clone, Copy, sunbird_sdk::Tag)]
enum Hook {}

struct RadialStatus;

#[sunbird_sdk::plugin(
    tags: Hook,
    grants: [native],
    description: "Draws presence-coloured rings around Discord avatars",
    version: "0.1.0",
    author: "Silverglass contributors; based on the GPL-3.0 RadialStatus work in PhoeCord",
    platform: ["linux-x86_64"],
    min_sunbird: "2026.12.06.2239",
    warning: "Loads a native library inside Discord to hook the Phoenix avatar renderer",
)]
impl Plugin for RadialStatus {
    async fn init() -> Result<(), String> {
        let (Some(url), Some(sha256)) = (
            option_env!("RADIAL_STATUS_NATIVE_LINUX_X86_64_URL"),
            option_env!("RADIAL_STATUS_NATIVE_LINUX_X86_64_SHA256"),
        ) else {
            return Err("this build has no Linux x86-64 native library".to_owned());
        };

        native::load(url.to_owned(), sha256.to_owned())
            .await
            .inspect_err(|_| {
                ui::toast("Silverglass Radial Status could not hook this Discord build");
            })?;

        Ok(())
    }
}
