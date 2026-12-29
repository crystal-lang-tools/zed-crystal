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
        resolve_command(
            id.as_ref(),
            || {
                let settings = zed::settings::LspSettings::for_worktree(id.as_ref(), worktree)?;
                Ok(settings.binary.and_then(|binary| binary.arguments))
            },
            |name| worktree.which(name),
            || self.downloaded_command(id),
        )
    }
}

fn resolve_command(
    name: &str,
    configured_args: impl FnOnce() -> Result<Option<Vec<String>>>,
    which: impl Fn(&str) -> Option<String>,
    download: impl FnOnce() -> Result<String>,
) -> Result<zed::Command> {
    let args = match name {
        "microlite" => vec!["--stdio".into()],
        // Older Zed versions request every registered server, ignoring opt_in_languages.
        // Require explicit arguments before looking up or downloading these servers.
        "marmennill" | "opal" | "clear-ls" | "crystalino" => configured_args()?
            .filter(|args| !args.is_empty())
            .ok_or_else(|| format!("Set lsp.{name}.binary.arguments to enable {name}."))?,
        "crystalline" | "liger" | "ameba-ls" => vec![],
        _ => return Err("Unsupported language server".into()),
    };
    let command = match which(name) {
        Some(path) => path,
        None if matches!(name, "microlite" | "ameba-ls" | "marmennill" | "opal") => download()?,
        None => return Err(format!("Please install {name} on $PATH.")),
    };
    Ok(zed::Command {
        command,
        args,
        env: Default::default(),
    })
}

impl CrystalExtension {
    fn downloaded_command(&mut self, id: &LanguageServerId) -> Result<String> {
        let name = id.as_ref();
        if let Some(command) = self.downloaded.get(name) {
            if release_ready(Path::new(command)) {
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
        ("marmennill", Mac, Aarch64) => "arm64-apple-darwin",
        ("marmennill", Linux, X8664) => "x86_64-unknown-linux-musl",
        ("marmennill", Windows, X8664) => "x86_64-pc-windows-msvc",
        ("microlite" | "opal", Mac, Aarch64) => "aarch64-apple-darwin",
        ("microlite" | "opal", Linux, Aarch64) => "aarch64-unknown-linux-gnu",
        ("microlite" | "opal", Linux, X8664) => "x86_64-unknown-linux-gnu",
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
    if matches!(server, "ameba-ls" | "opal") {
        let version = tag.strip_prefix('v').unwrap_or(tag);
        format!("{server}-{version}-{target}.{suffix}")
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
            release_ready(&entry.path().join(executable))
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
            "marmennill" => "marmenlind/marmennill",
            "opal" => "TunkShif/opal-ls",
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
    if release_ready(&Path::new(&dir).join(executable)) {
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
        if !release_ready(&Path::new(&dir).join(executable)) {
            return Err(format!("Could not install {name}: {error}"));
        }
    }
    Ok(dir)
}

const MARMENNILL_WINDOWS: &str = "marmennill.exe";
const DLL_LIST: &str = ".bundled-dlls";

fn release_ready(binary: &Path) -> bool {
    if !binary.is_file() {
        return false;
    }
    if !binary.ends_with(MARMENNILL_WINDOWS) {
        return true;
    }
    let Ok(dlls) = fs::read_to_string(binary.with_file_name(DLL_LIST)) else {
        return false;
    };
    !dlls.is_empty() && dlls.lines().all(|dll| binary.with_file_name(dll).is_file())
}

fn publish_release(staging: &Path, dir: &Path, executable: &str) -> std::io::Result<()> {
    let repair = dir.is_dir();
    if executable == MARMENNILL_WINDOWS {
        // DLL names include library versions and can change between releases.
        let mut dlls = Vec::new();
        for entry in fs::read_dir(staging)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.to_ascii_lowercase().ends_with(".dll") && entry.file_type()?.is_file() {
                if repair && !dir.join(&name).is_file() {
                    fs::rename(entry.path(), dir.join(&name))?;
                }
                dlls.push(name);
            }
        }
        if dlls.is_empty() {
            return Err(std::io::Error::new(
                ErrorKind::InvalidData,
                "Missing Marmennill DLLs",
            ));
        }
        fs::write(staging.join(DLL_LIST), dlls.join("\n"))?;
        if repair {
            fs::rename(staging.join(DLL_LIST), dir.join(DLL_LIST))?;
        }
    }

    if !repair {
        return fs::rename(staging, dir);
    }
    // Leave existing files alone, including binaries in use by another window.
    if !dir.join(executable).is_file() {
        fs::rename(staging.join(executable), dir.join(executable))?;
    }
    let _ = fs::remove_dir_all(staging);
    Ok(())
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
    fn microlite_prefers_path_then_downloads() {
        for local in [true, false] {
            let cmd = resolve_command(
                "microlite",
                || panic!("unexpected settings lookup"),
                |name| {
                    assert_eq!(name, "microlite");
                    local.then(|| "/bin/microlite".into())
                },
                || {
                    assert!(!local);
                    Ok("cached/microlite".into())
                },
            )
            .unwrap();
            assert_eq!(
                cmd.command,
                if local {
                    "/bin/microlite"
                } else {
                    "cached/microlite"
                }
            );
            assert_eq!(cmd.args, ["--stdio"]);
        }
    }

    #[test]
    fn crystalline_never_launches_microlite() {
        let cmd = resolve_command(
            "crystalline",
            || panic!("unexpected settings lookup"),
            |name| Some(format!("/bin/{name}")),
            || panic!(),
        )
        .unwrap();
        assert_eq!(cmd.command, "/bin/crystalline");
        assert!(cmd.args.is_empty());

        let missing = resolve_command(
            "crystalline",
            || panic!("unexpected settings lookup"),
            |name| (name == "microlite").then(|| "/bin/microlite".into()),
            || panic!("Crystalline is installed manually"),
        );
        assert!(matches!(missing, Err(message) if message.contains("install crystalline")));
    }

    #[test]
    fn optional_servers_require_explicit_arguments_before_lookup_or_download() {
        for (name, arg) in [
            ("marmennill", "--stdio"),
            ("crystalino", "--stdio"),
            ("opal", "lsp"),
            ("clear-ls", "lsp"),
        ] {
            for args in [None, Some(vec![])] {
                let disabled = resolve_command(
                    name,
                    || Ok(args),
                    |_| panic!("unexpected lookup"),
                    || panic!("unexpected download"),
                );
                assert!(matches!(disabled, Err(message) if message.contains("binary.arguments")));
            }
            let cmd = resolve_command(
                name,
                || Ok(Some(vec![arg.into()])),
                |s| Some(s.to_owned()),
                || panic!(),
            )
            .unwrap();
            assert_eq!(cmd.command, name);
            assert_eq!(cmd.args, [arg]);
        }
    }

    #[test]
    fn repairs_incomplete_release() -> std::io::Result<()> {
        let root = std::env::temp_dir().join(format!("zed-crystal-test-{}", std::process::id()));
        fs::create_dir(&root)?;
        let dir = root.join("release-v0.2.0");
        let staging = root.join(".download-0");
        fs::create_dir(&dir)?;
        fs::write(dir.join("LICENSE"), "license")?;
        fs::create_dir(&staging)?;
        fs::write(staging.join("marmennill.exe"), "binary")?;
        fs::write(staging.join("gc.dll"), "dependency")?;
        publish_release(&staging, &dir, "marmennill.exe")?;
        assert_eq!(fs::read_to_string(dir.join("gc.dll"))?, "dependency");
        assert_eq!(fs::read_to_string(dir.join("marmennill.exe"))?, "binary");
        assert!(!staging.exists());
        fs::remove_dir_all(root)
    }

    #[test]
    fn skips_and_repairs_releases_missing_a_bundled_dll() -> std::io::Result<()> {
        let root = std::env::temp_dir().join(format!("zed-crystal-dll-{}", std::process::id()));
        fs::create_dir(&root)?;
        let cache = root.to_str().unwrap();
        let install = |dir: &Path| -> std::io::Result<()> {
            let staging = root.join(".download");
            fs::create_dir(&staging)?;
            fs::write(staging.join(MARMENNILL_WINDOWS), "binary")?;
            fs::write(staging.join("gc.dll"), "gc")?;
            fs::write(staging.join("libcrypto-4-x64.dll"), "crypto")?;
            publish_release(&staging, dir, MARMENNILL_WINDOWS)
        };
        let previous = root.join("release-v0.20.0");
        let latest = root.join("release-v0.21.1");
        let binary = latest.join(MARMENNILL_WINDOWS);
        install(&previous)?;
        install(&latest)?;
        assert!(release_ready(&binary));
        fs::remove_file(latest.join("gc.dll"))?;
        assert!(!release_ready(&binary));
        assert_eq!(
            installed_releases(cache, MARMENNILL_WINDOWS),
            [format!("{cache}/release-v0.20.0")]
        );
        install(&latest)?;
        assert!(release_ready(&binary));
        assert_eq!(installed_releases(cache, MARMENNILL_WINDOWS).len(), 2);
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
        for (os, arch, expected) in [
            (Mac, Aarch64, "marmennill-arm64-apple-darwin.tar.gz"),
            (Linux, X8664, "marmennill-x86_64-unknown-linux-musl.tar.gz"),
            (Windows, X8664, "marmennill-x86_64-pc-windows-msvc.zip"),
        ] {
            let target = release_target("marmennill", os, arch).unwrap();
            assert_eq!(asset_name("marmennill", "v0.21.1", target), expected);
        }
        for (os, arch, expected) in [
            (Mac, Aarch64, "opal-0.29.6-aarch64-apple-darwin.tar.gz"),
            (
                Linux,
                Aarch64,
                "opal-0.29.6-aarch64-unknown-linux-gnu.tar.gz",
            ),
            (Linux, X8664, "opal-0.29.6-x86_64-unknown-linux-gnu.tar.gz"),
        ] {
            let target = release_target("opal", os, arch).unwrap();
            assert_eq!(asset_name("opal", "v0.29.6", target), expected);
        }
        assert_eq!(release_target("marmennill", Linux, Aarch64), None);
        assert_eq!(release_target("opal", Windows, X8664), None);
        assert_eq!(release_target("microlite", Mac, X8664), None);
        assert_eq!(release_target("ameba-ls", Windows, Aarch64), None);
    }
}
