use eyre::Result;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Deserialize, Debug)]
pub struct KitchenToml {
    pub name: Option<String>,
    pub system_packages: Option<Vec<String>>,
    pub files: Option<Vec<File>>,
    pub container: Option<Container>,

    #[serde(flatten)]
    pub extension_configs: toml::Table,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Container {
    pub base_image: Option<String>,
    pub workspace_mount_path: Option<PathBuf>,
    // TODO support multiple networks
    pub network: Option<String>,
    pub additional_mounts: Option<Vec<Mount>>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct File {
    pub src: String, // support relative paths
    pub dest: String,
    pub owner: Option<String>,
    pub mode: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Mount {
    pub source: PathBuf,
    pub target: PathBuf,
    // #[serde(rename = "type", default = "MountType::default")]
    // pub mount_type: MountType,
}

#[derive(Deserialize, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum MountType {
    #[default]
    Bind,
    Volume,
    Tmpfs,
    Image,
    Npipe,
    Cluster,
}

pub fn load(workspace: &PathBuf) -> Result<Option<KitchenToml>> {
    let path = workspace.join(".kitchen.toml");
    if !path.exists() {
        return Ok(None);
    }
    let contents = std::fs::read_to_string(&path)?;
    Ok(Some(toml::from_str(&contents)?))
}
