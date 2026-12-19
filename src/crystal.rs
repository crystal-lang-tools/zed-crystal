use zed_extension_api::{self as zed, LanguageServerId, Result};

struct CrystalExtension;

impl zed::Extension for CrystalExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let name = id.as_ref();
        let command = match name {
            "crystalline" | "liger" | "ameba-ls" => worktree
                .which(name)
                .ok_or_else(|| format!("Please install {name} on $PATH."))?,
            _ => return Err("Unsupported language server".into()),
        };
        Ok(zed::Command {
            command,
            args: vec![],
            env: Default::default(),
        })
    }
}

zed::register_extension!(CrystalExtension);
