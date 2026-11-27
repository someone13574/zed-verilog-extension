use super::LanguageServer;
use zed_extension_api::{self as zed, settings::LspSettings};

#[derive(Default)]
pub struct Astli {
    cached_binary: Option<String>,
}

impl Astli {
    /// `astli lsp`, unless `lsp.astli.binary` in the settings names another
    /// binary or other arguments, such as `--offline` to never fetch the
    /// dependencies a design lacks.
    pub fn command(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        let binary = LspSettings::for_worktree(Self::LANGUAGE_SERVER_ID, worktree)
            .ok()
            .and_then(|settings| settings.binary);
        // Zed hands over an empty list where the settings give no arguments.
        let args = (binary.as_ref())
            .and_then(|binary| binary.arguments.clone())
            .filter(|args| !args.is_empty())
            .unwrap_or_else(|| vec!["lsp".to_string()]);
        let command = match binary.and_then(|binary| binary.path) {
            Some(path) => path,
            None => self.get_binary(language_server_id, worktree)?,
        };
        // Fetching a dependency may run `git-lfs`, which needs the user's
        // `PATH`.
        Ok(zed::Command {
            command,
            args,
            env: worktree.shell_env(),
        })
    }

    fn target(os: zed::Os, arch: zed::Architecture) -> zed::Result<&'static str> {
        Ok(match (os, arch) {
            (zed::Os::Mac, zed::Architecture::Aarch64) => "aarch64-apple-darwin",
            (zed::Os::Linux, zed::Architecture::Aarch64) => "aarch64-unknown-linux-gnu",
            (zed::Os::Linux, zed::Architecture::X8664) => "x86_64-unknown-linux-gnu",
            (zed::Os::Windows, zed::Architecture::X8664) => "x86_64-pc-windows-msvc",
            (os, arch) => return Err(format!("architecture {arch:?} not supported on {os:?}")),
        })
    }
}

impl LanguageServer for Astli {
    const LANGUAGE_SERVER_ID: &'static str = "astli";
    const DOWNLOAD_REPO: &'static str = "fischeti/astli";
    const DOWNLOAD_TAG: &'static str = "v0.8.1";

    fn get_cached_binary(&self) -> Option<String> {
        self.cached_binary.clone()
    }

    fn set_cached_binary(&mut self, cached_bin: Option<String>) {
        self.cached_binary = cached_bin;
    }

    fn binary_name(os: zed::Os) -> String {
        match os {
            zed::Os::Mac | zed::Os::Linux => "astli",
            zed::Os::Windows => "astli.exe",
        }
        .to_string()
    }

    fn binary_path(_version: &str, os: zed::Os, arch: zed::Architecture) -> zed::Result<String> {
        // The tarball holds the binary in a directory named after the
        // archive; the zip holds it at the top.
        Ok(match os {
            zed::Os::Windows => Self::binary_name(os),
            _ => format!("astli-cli-{}/astli", Self::target(os, arch)?),
        })
    }

    fn asset_name(_version: &str, os: zed::Os, arch: zed::Architecture) -> zed::Result<String> {
        let extension = match os {
            zed::Os::Windows => "zip",
            _ => "tar.gz",
        };
        Ok(format!("astli-cli-{}.{extension}", Self::target(os, arch)?))
    }
}
