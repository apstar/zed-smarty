use std::{fs, path::PathBuf};
use zed_extension_api::{self as zed, Result};

const SERVER_REPO: &str = "https://github.com/ssigwart/vscode-smarty/archive/refs/heads/main.zip";

struct SmartyExtension {
  server_path: Option<String>,
}

impl SmartyExtension {
  fn language_server_binary(
    &mut self,
    server_id: &zed_extension_api::LanguageServerId,
    _worktree: &zed::Worktree,
  ) -> Result<String> {
    if let Some(path) = _worktree.which("smarty-language-server") {
      return Ok(path);
    }

    // TODO: Fix, there should be an option for this lsp to work with node directly instead of compiling to JS
    if let Some(path) = &self.server_path {
      return Ok(path.to_owned());
    }
    let dirname = &mut server_id.to_string();
    dirname.push_str("-main");
    let path = PathBuf::new()
      .join(dirname)
      .join("server/src/smarty/server.ts");

    if fs::metadata(path.as_path()).map_or(false, |stat| stat.is_file()) {
      return Ok(path.to_string_lossy().to_string());
    }

    zed::set_language_server_installation_status(
      &server_id,
      &zed::LanguageServerInstallationStatus::Downloading,
    );
    zed::download_file(&SERVER_REPO, ".", zed::DownloadedFileType::Zip)
      .map_err(|e| {
        zed::set_language_server_installation_status(
          &server_id,
          &zed::LanguageServerInstallationStatus::Failed(format!("failed to download file: {e}")),
        );
      })
      .unwrap();

    self.server_path = Some(path.to_string_lossy().to_string());
    Ok(path.to_string_lossy().to_string())
  }
}

impl zed::Extension for SmartyExtension {
  fn new() -> Self {
    Self { server_path: None }
  }

  fn language_server_command(
    &mut self,
    language_server_id: &zed_extension_api::LanguageServerId,
    _worktree: &zed::Worktree,
  ) -> Result<zed::Command> {
    zed::set_language_server_installation_status(
      &language_server_id,
      &zed::LanguageServerInstallationStatus::CheckingForUpdate,
    );
    let path = self
      .language_server_binary(&language_server_id, _worktree)
      .unwrap();
    zed::set_language_server_installation_status(
      &language_server_id,
      &zed::LanguageServerInstallationStatus::None,
    );

    Ok(zed::Command {
      command: path,
      args: vec!["--stdio".to_string()],
      // command: zed::node_binary_path()?,
      // args: vec![
      //   env::current_dir()
      //     .unwrap()
      //     .join(path.as_str())
      //     .to_string_lossy()
      //     .to_string(),
      //   "--stdio".to_string(),
      // ],
      env: Default::default(),
    })
  }
}

zed::register_extension!(SmartyExtension);
