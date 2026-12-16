use async_trait::async_trait;

use eyre::Result;

use crate::extensions::Extension;
use crate::image::Containerfile;
use crate::image::ContextFile;
use crate::kitchen::KitchenConfig;

const GHOSTTY_TERMINFO: &[u8] = include_bytes!("../../resources/ghostty/ghostty.terminfo");

// Add the ghostty terminfo
// if ghostty every publishes a terminfo, download from there instead of pacakging
// see: https://github.com/ghostty-org/ghostty/issues/9917
// Note on alpine we'll need to run `apk add ncurses` to get tic
pub struct Ghostty {}

impl Ghostty {
    pub fn from_toml(_v: &toml::Value) -> Result<Self> {
        Ok(Self {})
    }
}

#[async_trait]
impl Extension for Ghostty {
    fn name(&self) -> &'static str {
        "ghostty"
    }

    fn image_context(&self, _k: &KitchenConfig) -> Result<Vec<ContextFile>> {
        Ok(vec![ContextFile::new(
            "ghostty/ghostty.terminfo",
            GHOSTTY_TERMINFO,
        )])
    }

    fn image_instructions(&self, _k: &KitchenConfig) -> Result<Option<Containerfile>> {
        Ok(Some(
            Containerfile::new()
                .copy("ghostty/ghostty.terminfo", "/tmp/ghostty.terminfo")
                .run("tic -x -o /usr/share/terminfo /tmp/ghostty.terminfo && rm /tmp/ghostty.terminfo && infocmp xterm-ghostty > /dev/null"),
        ))
    }
}
