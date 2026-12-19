use zed_extension_api::{self as zed, Result};

struct CrystalExtension;

impl zed::Extension for CrystalExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let server = language_server_id.as_ref();
        let args = match server {
            "liger" | "crystalline" | "ameba-ls" => vec![],
            "microlite" => vec!["--stdio".to_string()],
            _ => return Err("Unsupported language server".to_string()),
        };
        let path = worktree.which(server).ok_or_else(|| {
            format!("Please install {server} manually and make sure it is on $PATH.")
        })?;
        Ok(zed::Command {
            command: path,
            args,
            env: Default::default(),
        })
    }
}

zed::register_extension!(CrystalExtension);
