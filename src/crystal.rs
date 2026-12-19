use std::{collections::HashMap, fs, io::ErrorKind, path::Path};

use zed_extension_api::{self as zed, LanguageServerId, LanguageServerInstallationStatus, Result};

#[derive(Default)]
struct CrystalExtension {
    downloaded: HashMap<String, String>,
}

impl zed::Extension for CrystalExtension {
    fn new() -> Self {
        Self::default()
    }

    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let name = id.as_ref();
        let command = match name {
            "microlite" | "ameba-ls" => match worktree.which(name) {
                Some(path) => path,
                None => self.downloaded_command(id)?,
            },
            "crystalline" | "liger" => worktree
                .which(name)
                .ok_or_else(|| format!("Please install {name} on $PATH."))?,
            _ => return Err("Unsupported language server".into()),
        };
        let args = if name == "microlite" {
            vec!["--stdio".into()]
        } else {
            vec![]
        };

        Ok(zed::Command {
            command,
            args,
            env: Default::default(),
        })
    }
}

impl CrystalExtension {
    fn downloaded_command(&mut self, id: &LanguageServerId) -> Result<String> {
        let name = id.as_ref();
        if let Some(command) = self.downloaded.get(name) {
            if Path::new(command).is_file() {
                return Ok(command.clone());
            }
        }

        let (os, arch) = zed::current_platform();
        let target = release_target(name, os, arch).ok_or_else(|| {
            format!("No prebuilt {name} for this platform. Install {name} on $PATH.")
        })?;
        let executable = match os {
            zed::Os::Windows => format!("{name}.exe"),
            _ => name.to_owned(),
        };
        let cache = format!("{name}/{target}");
        let installed = installed_releases(&cache, &executable);
        let dir = match install_release(id, target, &cache, &executable) {
            Ok(dir) => {
                // Keep one previous release alongside the current one.
                for old in installed.iter().filter(|old| **old != dir).skip(1) {
                    let _ = fs::remove_dir_all(old);
                }
                dir
            }
            Err(error) => installed.into_iter().next().ok_or(error)?,
        };
        let command = format!("{dir}/{executable}");
        self.downloaded.insert(name.to_owned(), command.clone());
        Ok(command)
    }
}

fn release_target(name: &str, os: zed::Os, arch: zed::Architecture) -> Option<&'static str> {
    use zed::{
        Architecture::{Aarch64, X8664},
        Os::{Linux, Mac, Windows},
    };
    Some(match (name, os, arch) {
        ("ameba-ls", Mac, Aarch64) => "darwin-aarch64",
        ("ameba-ls", Mac, X8664) => "darwin-x86_64",
        ("ameba-ls", Linux, Aarch64) => "linux-musl-aarch64",
        ("ameba-ls", Linux, X8664) => "linux-musl-x86_64",
        ("ameba-ls", Windows, X8664) => "windows-msvc-x86_64",
        ("microlite", Mac, Aarch64) => "aarch64-apple-darwin",
        ("microlite", Linux, Aarch64) => "aarch64-unknown-linux-gnu",
        ("microlite", Linux, X8664) => "x86_64-unknown-linux-gnu",
        ("microlite", Windows, X8664) => "x86_64-pc-windows-msvc",
        _ => return None,
    })
}

fn asset_name(server: &str, tag: &str, target: &str) -> String {
    let suffix = if target.contains("windows") {
        "zip"
    } else {
        "tar.gz"
    };
    if server == "ameba-ls" {
        let version = tag.strip_prefix('v').unwrap_or(tag);
        format!("ameba-ls-{version}-{target}.{suffix}")
    } else {
        format!("{server}-{target}.{suffix}")
    }
}

fn version(tag: &str) -> Option<semver::Version> {
    tag.strip_prefix('v').unwrap_or(tag).parse().ok()
}

fn installed_releases(cache: &str, executable: &str) -> Vec<String> {
    let Ok(entries) = fs::read_dir(cache) else {
        return Vec::new();
    };
    let mut releases: Vec<_> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let version = version(name.strip_prefix("release-")?)?;
            entry
                .path()
                .join(executable)
                .is_file()
                .then(|| (version, format!("{cache}/{name}")))
        })
        .collect();
    releases.sort_unstable_by(|a, b| b.cmp(a));
    releases.into_iter().map(|(_, path)| path).collect()
}

fn install_release(
    id: &LanguageServerId,
    target: &str,
    cache: &str,
    executable: &str,
) -> Result<String> {
    zed::set_language_server_installation_status(
        id,
        &LanguageServerInstallationStatus::CheckingForUpdate,
    );
    let release = zed::latest_github_release(
        match id.as_ref() {
            "ameba-ls" => "crystal-ameba/ameba-ls",
            "microlite" => "nobodywasishere/microlite",
            _ => return Err("Unsupported language server".into()),
        },
        zed::GithubReleaseOptions {
            require_assets: true,
            pre_release: false,
        },
    )
    .map_err(|error| format!("Could not check for a {id} release: {error}."))?;

    let tag = release.version;
    version(&tag).ok_or_else(|| format!("Invalid {id} version: {tag}"))?;
    let dir = format!("{cache}/release-{tag}");
    if Path::new(&dir).join(executable).is_file() {
        return Ok(dir);
    }

    let name = asset_name(id.as_ref(), &tag, target);
    let kind = if name.ends_with(".zip") {
        zed::DownloadedFileType::Zip
    } else {
        zed::DownloadedFileType::GzipTar
    };
    let asset = release
        .assets
        .iter()
        .find(|asset| asset.name == name)
        .ok_or_else(|| format!("{id} {tag} does not include {name}"))?;

    zed::set_language_server_installation_status(
        id,
        &LanguageServerInstallationStatus::Downloading,
    );
    println!("{id} was not found on PATH. Downloading {id} {tag}.");
    let staging = create_staging_dir(cache)?;
    let binary = format!("{staging}/{executable}");
    let result = zed::download_file(&asset.download_url, &staging, kind)
        .and_then(|_| {
            if !Path::new(&binary).is_file() {
                return Err(format!("Missing {executable}"));
            }
            zed::make_file_executable(&binary)
        })
        .and_then(|_| {
            publish_release(Path::new(&staging), Path::new(&dir), executable)
                .map_err(|e| e.to_string())
        });
    if let Err(error) = result {
        let _ = fs::remove_dir_all(&staging);
        // Another Zed instance may have installed the same release.
        if !Path::new(&dir).join(executable).is_file() {
            return Err(format!("Could not install {name}: {error}"));
        }
    }
    Ok(dir)
}

fn publish_release(staging: &Path, dir: &Path, executable: &str) -> std::io::Result<()> {
    // A previous install may still contain debug files but no executable.
    if dir.is_dir() && !dir.join(executable).exists() {
        fs::rename(staging.join(executable), dir.join(executable))?;
        let _ = fs::remove_dir_all(staging);
        return Ok(());
    }
    fs::rename(staging, dir)
}

fn create_staging_dir(cache_dir: &str) -> Result<String> {
    fs::create_dir_all(cache_dir)
        .map_err(|error| format!("Could not create cache {cache_dir}: {error}."))?;
    let mut index = 0;
    loop {
        let directory = format!("{cache_dir}/.download-{index}");
        match fs::create_dir(&directory) {
            Ok(()) => return Ok(directory),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => index += 1,
            Err(error) => return Err(format!("Could not stage download in {cache_dir}: {error}.")),
        }
    }
}

zed::register_extension!(CrystalExtension);

#[cfg(test)]
mod tests {
    use super::*;
    use zed::{
        Architecture::{Aarch64, X8664},
        Os::{Linux, Mac, Windows},
    };

    #[test]
    fn repairs_incomplete_release() -> std::io::Result<()> {
        let root = std::env::temp_dir().join(format!("zed-crystal-test-{}", std::process::id()));
        fs::create_dir(&root)?;
        let dir = root.join("release-v0.2.0");
        let staging = root.join(".download-0");
        fs::create_dir(&dir)?;
        fs::write(dir.join("LICENSE"), "license")?;
        fs::create_dir(&staging)?;
        fs::write(staging.join("ameba-ls"), "binary")?;
        publish_release(&staging, &dir, "ameba-ls")?;
        assert_eq!(fs::read_to_string(dir.join("ameba-ls"))?, "binary");
        assert!(!staging.exists());
        fs::remove_dir_all(root)
    }

    #[test]
    fn published_assets() {
        for (os, arch, expected) in [
            (Mac, Aarch64, "ameba-ls-0.2.0-darwin-aarch64.tar.gz"),
            (Mac, X8664, "ameba-ls-0.2.0-darwin-x86_64.tar.gz"),
            (Linux, Aarch64, "ameba-ls-0.2.0-linux-musl-aarch64.tar.gz"),
            (Linux, X8664, "ameba-ls-0.2.0-linux-musl-x86_64.tar.gz"),
            (Windows, X8664, "ameba-ls-0.2.0-windows-msvc-x86_64.zip"),
        ] {
            let target = release_target("ameba-ls", os, arch).unwrap();
            assert_eq!(asset_name("ameba-ls", "v0.2.0", target), expected);
        }
        for (os, arch, expected) in [
            (Mac, Aarch64, "microlite-aarch64-apple-darwin.tar.gz"),
            (Linux, Aarch64, "microlite-aarch64-unknown-linux-gnu.tar.gz"),
            (Linux, X8664, "microlite-x86_64-unknown-linux-gnu.tar.gz"),
            (Windows, X8664, "microlite-x86_64-pc-windows-msvc.zip"),
        ] {
            let target = release_target("microlite", os, arch).unwrap();
            assert_eq!(asset_name("microlite", "v0.42.3", target), expected);
        }
        assert_eq!(release_target("microlite", Mac, X8664), None);
        assert_eq!(release_target("ameba-ls", Windows, Aarch64), None);
    }
}
