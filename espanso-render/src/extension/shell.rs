/*
 * This file is part of espanso.
 *
 * Copyright (C) 2019-2022 Federico Terzi
 *
 * espanso is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * espanso is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with espanso.  If not, see <https://www.gnu.org/licenses/>.
 */

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    process::{Command, Output},
};

use crate::{Extension, ExtensionOutput, ExtensionResult, Params, Value};
use log::{error, info};
use thiserror::Error;

#[derive(Default)]
pub enum Shell {
    #[default]
    Bash,
    Fish,
    Nu,
    Pwsh, // PowerShell Core is also a native Linux shell.
    Sh,
    Zsh,
}

impl Shell {
    fn execute_cmd(&self, cmd: &str, vars: &HashMap<String, String>) -> std::io::Result<Output> {
        let (program, flag) = match self {
            Self::Bash => ("bash", "-c"),
            Self::Fish => ("fish", "-c"),
            Self::Nu => ("nu", "--commands"),
            Self::Pwsh => ("pwsh", "-Command"),
            Self::Sh => ("sh", "-c"),
            Self::Zsh => ("zsh", "-c"),
        };
        Command::new(program).args([flag, cmd]).envs(vars).output()
    }

    fn from_string(shell: &str) -> Option<Self> {
        match shell {
            "bash" => Some(Self::Bash),
            "fish" => Some(Self::Fish),
            "nu" => Some(Self::Nu),
            "pwsh" => Some(Self::Pwsh),
            "sh" => Some(Self::Sh),
            "zsh" => Some(Self::Zsh),
            _ => None,
        }
    }
}

pub struct ShellExtension {
    config_path: PathBuf,
}

#[allow(clippy::new_without_default)]
impl ShellExtension {
    pub fn new(config_path: &Path) -> Self {
        Self {
            config_path: config_path.to_owned(),
        }
    }
}

impl Extension for ShellExtension {
    fn name(&self) -> &'static str {
        "shell"
    }

    fn calculate(
        &self,
        _: &crate::Context,
        scope: &crate::Scope,
        params: &Params,
    ) -> crate::ExtensionResult {
        if let Some(Value::String(cmd)) = params.get("cmd") {
            let shell = if let Some(Value::String(shell_param)) = params.get("shell") {
                if let Some(shell) = Shell::from_string(shell_param) {
                    shell
                } else {
                    return ExtensionResult::Error(
                        ShellExtensionError::InvalidShell(shell_param.clone()).into(),
                    );
                }
            } else {
                Shell::default()
            };

            let mut env_variables = super::util::convert_to_env_variables(scope);
            env_variables.insert(
                "CONFIG".to_string(),
                self.config_path.to_string_lossy().to_string(),
            );

            match shell.execute_cmd(cmd, &env_variables) {
                Ok(output) => {
                    let output_str = String::from_utf8_lossy(&output.stdout);
                    let error_str = String::from_utf8_lossy(&output.stderr);

                    let debug = params
                        .get("debug")
                        .and_then(|v| v.as_bool())
                        .copied()
                        .unwrap_or(false);

                    if debug {
                        info!("debug information for command> {cmd}");
                        info!("exit status: '{}'", output.status);
                        info!("stdout: '{output_str}'");
                        info!("stderr: '{error_str}'");
                        info!(
                            "this debug information was shown because the 'debug' option is true."
                        );
                    }

                    if !output.status.success() {
                        error!(
                            "shell command exited with code: {} and error: {}",
                            output.status, error_str
                        );

                        return ExtensionResult::Error(
                            ShellExtensionError::ExecutionError(error_str.to_string()).into(),
                        );
                    }

                    let trim = params
                        .get("trim")
                        .and_then(|v| v.as_bool())
                        .copied()
                        .unwrap_or(true);

                    let output = if trim {
                        output_str.trim().to_owned()
                    } else {
                        output_str.to_string()
                    };

                    ExtensionResult::Success(ExtensionOutput::Single(output))
                }
                Err(error) => ExtensionResult::Error(
                    ShellExtensionError::ExecutionFailed(cmd.clone(), error.into()).into(),
                ),
            }
        } else {
            ExtensionResult::Error(ShellExtensionError::MissingCmdParameter.into())
        }
    }
}

#[derive(Error, Debug)]
pub enum ShellExtensionError {
    #[error("missing 'cmd' parameter")]
    MissingCmdParameter,

    #[error("invalid shell: `{0}` is not a valid one")]
    InvalidShell(String),

    #[error("could not execute command: '`{0}`', error: '`{1}`'")]
    ExecutionFailed(String, anyhow::Error),

    #[error("command reported error: '`{0}`'")]
    ExecutionError(String),
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_linux_shell_choices_are_supported() {
        for name in ["bash", "fish", "nu", "pwsh", "sh", "zsh"] {
            assert!(super::Shell::from_string(name).is_some());
        }
        for name in ["cmd", "powershell", "wsl", "wsl2"] {
            assert!(super::Shell::from_string(name).is_none());
        }
    }
    use super::*;
    use crate::Scope;

    #[test]
    fn shell_not_trimmed() {
        let extension = ShellExtension::new(&PathBuf::new());

        let param = vec![
            (
                "cmd".to_string(),
                Value::String("echo \"hello world\"".to_string()),
            ),
            ("trim".to_string(), Value::Bool(false)),
        ]
        .into_iter()
        .collect::<Params>();

        assert_eq!(
            extension
                .calculate(&crate::Context::default(), &HashMap::default(), &param)
                .into_success()
                .unwrap(),
            ExtensionOutput::Single("hello world\n".to_string())
        );
    }

    #[test]
    fn shell_trimmed() {
        let extension = ShellExtension::new(&PathBuf::new());

        let param = vec![(
            "cmd".to_string(),
            Value::String("echo \"hello world\"".to_string()),
        )]
        .into_iter()
        .collect::<Params>();

        assert_eq!(
            extension
                .calculate(&crate::Context::default(), &HashMap::default(), &param)
                .into_success()
                .unwrap(),
            ExtensionOutput::Single("hello world".to_string())
        );
    }

    #[test]
    fn pipes() {
        let extension = ShellExtension::new(&PathBuf::new());

        let param = vec![(
            "cmd".to_string(),
            Value::String("echo \"hello world\" | cat".to_string()),
        )]
        .into_iter()
        .collect::<Params>();
        assert_eq!(
            extension
                .calculate(&crate::Context::default(), &HashMap::default(), &param)
                .into_success()
                .unwrap(),
            ExtensionOutput::Single("hello world".to_string())
        );
    }

    #[test]
    fn var_injection() {
        let extension = ShellExtension::new(&PathBuf::new());

        let param = vec![(
            "cmd".to_string(),
            Value::String("echo $ESPANSO_VAR1".to_string()),
        )]
        .into_iter()
        .collect::<Params>();
        let mut scope = Scope::new();
        scope.insert("var1", ExtensionOutput::Single("hello world".to_string()));
        assert_eq!(
            extension
                .calculate(&crate::Context::default(), &scope, &param)
                .into_success()
                .unwrap(),
            ExtensionOutput::Single("hello world".to_string())
        );
    }

    #[test]
    fn invalid_command() {
        let extension = ShellExtension::new(&PathBuf::new());

        let param = vec![(
            "cmd".to_string(),
            Value::String("nonexistentcommand".to_string()),
        )]
        .into_iter()
        .collect::<Params>();
        assert!(matches!(
            extension.calculate(&crate::Context::default(), &HashMap::default(), &param),
            ExtensionResult::Error(_)
        ));
    }

    #[test]
    fn exit_error() {
        let extension = ShellExtension::new(&PathBuf::new());

        let param = vec![("cmd".to_string(), Value::String("exit 1".to_string()))]
            .into_iter()
            .collect::<Params>();
        assert!(matches!(
            extension.calculate(&crate::Context::default(), &HashMap::default(), &param),
            ExtensionResult::Error(_)
        ));
    }
}
