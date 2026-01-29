use std::fs;
use zed_extension_api::{self as zed, Command, ContextServerId, Project, Result};

const REPO_NAME: &str = "containers/kubernetes-mcp-server";
const BINARY_NAME_PREFIX: &str = "kubernetes-mcp-server";

struct KubernetesModelContextExtension {
    cached_binary_path: Option<String>,
}

impl KubernetesModelContextExtension {
    fn context_server_binary_path(
        &mut self,
        _context_server_id: &ContextServerId,
    ) -> Result<String> {
        if let Some(path) = &self.cached_binary_path
            && fs::metadata(path).is_ok_and(|stat| stat.is_file())
        {
            return Ok(path.clone());
        }

        let release = zed::latest_github_release(
            REPO_NAME,
            zed::GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )?;

        let (platform, arch) = zed::current_platform();
        let asset_name = format!(
            "{BINARY_NAME_PREFIX}-{os}-{arch}{suffix}",
            os = match platform {
                zed::Os::Mac => "darwin",
                zed::Os::Linux => "linux",
                zed::Os::Windows => "windows",
            },
            arch = match arch {
                zed::Architecture::X8664 => "amd64",
                zed::Architecture::Aarch64 => "arm64",
                zed::Architecture::X86 => {
                    return Err("x86 architecture is not supported".into());
                }
            },
            suffix = match platform {
                zed::Os::Windows => ".exe",
                _ => "",
            }
        );

        let asset = release
            .assets
            .iter()
            .find(|asset| asset.name == asset_name)
            .ok_or_else(|| format!("no asset found matching {:?}", asset_name))?;

        let binary_path = format!(
            "{BINARY_NAME_PREFIX}-{version}{suffix}",
            version = release.version,
            suffix = match platform {
                zed::Os::Windows => ".exe",
                _ => "",
            }
        );

        if !fs::metadata(&binary_path).is_ok_and(|stat| stat.is_file()) {
            zed::download_file(
                &asset.download_url,
                &binary_path,
                zed::DownloadedFileType::Uncompressed,
            )
            .map_err(|e| format!("failed to download file: {e}"))?;

            zed::make_file_executable(&binary_path)?;

            // Remove old versions
            let entries =
                fs::read_dir(".").map_err(|e| format!("failed to list working directory {e}"))?;
            for entry in entries {
                let entry = entry.map_err(|e| format!("failed to load directory entry {e}"))?;
                if entry.file_name().to_str() != Some(&binary_path) {
                    fs::remove_file(entry.path()).ok();
                }
            }
        }

        self.cached_binary_path = Some(binary_path.clone());
        Ok(binary_path)
    }
}

impl zed::Extension for KubernetesModelContextExtension {
    fn new() -> Self {
        Self {
            cached_binary_path: None,
        }
    }

    fn context_server_command(
        &mut self,
        context_server_id: &ContextServerId,
        _project: &Project,
    ) -> Result<Command> {
        Ok(Command {
            command: self.context_server_binary_path(context_server_id)?,
            args: vec![],
            env: vec![],
        })
    }
}

zed::register_extension!(KubernetesModelContextExtension);
