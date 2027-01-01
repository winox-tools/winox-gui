use std::{
    fs, io,
    path::{Path, PathBuf},
    process::{Command, Output},
};

#[derive(Clone, Debug)]
pub struct Module {
    id: String,
    source: ModuleSource,
}

#[derive(Clone, Debug)]
enum ModuleSource {
    Installed(PathBuf),
    Portable(PathBuf),
    Release,
}

impl Module {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn is_installed(&self) -> bool {
        matches!(self.source, ModuleSource::Installed(_))
    }

    pub fn description(&self) -> &'static str {
        match self.id() {
            "mftree" => "Анализ файлов и папок на NTFS",
            "uninst" => "Просмотр установленных приложений Windows",
            _ => "Утилита Winox",
        }
    }

    pub fn actions(&self) -> &'static [(&'static str, &'static [&'static str])] {
        match self.id() {
            "mftree" if self.is_installed() => &[
                ("Обзор системного диска", &["--overview"]),
                ("Справка", &["--help"]),
            ],
            "mftree" => &[
                ("Сводка системного диска", &["--summary"]),
                ("Справка", &["--help"]),
            ],
            "uninst" => &[("Список приложений", &["list"]), ("Справка", &["--help"])],
            _ => &[("Справка", &["--help"])],
        }
    }

    pub fn run(&self, arguments: &[&str]) -> io::Result<Output> {
        if self.id() == "mftree" && matches!(arguments, ["--overview"] | ["--summary"]) {
            let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
            return self.run_args(&[drive.as_str(), arguments[0]]);
        }
        self.run_args(arguments)
    }

    pub fn run_args(&self, arguments: &[&str]) -> io::Result<Output> {
        match &self.source {
            ModuleSource::Installed(executable) | ModuleSource::Portable(executable) => {
                self.run_executable(executable, arguments)
            }
            ModuleSource::Release => self.run_release(arguments),
        }
    }

    fn run_executable(&self, executable: &Path, arguments: &[&str]) -> io::Result<Output> {
        let mut command = Command::new(executable);
        command.args(arguments);
        run_hidden(&mut command)
    }

    #[cfg(windows)]
    fn run_release(&self, arguments: &[&str]) -> io::Result<Output> {
        let (_temporary, executable) = self.download_release()?;
        self.run_executable(&executable, arguments)
    }

    #[cfg(windows)]
    pub fn run_elevated(&self, arguments: &[&str]) -> io::Result<u32> {
        match &self.source {
            ModuleSource::Installed(executable) | ModuleSource::Portable(executable) => {
                elevated::run(executable, arguments)
            }
            ModuleSource::Release => {
                let (_temporary, executable) = self.download_release()?;
                elevated::run(&executable, arguments)
            }
        }
    }

    #[cfg(windows)]
    fn download_release(&self) -> io::Result<(tempfile::TempDir, PathBuf)> {
        let system_root = std::env::var_os("SystemRoot")
            .ok_or_else(|| io::Error::other("SystemRoot is unavailable"))?;
        let system_directory = PathBuf::from(system_root).join("System32");
        let powershell = system_directory.join("WindowsPowerShell/v1.0/powershell.exe");
        let temporary = tempfile::Builder::new().prefix("winox-").tempdir()?;
        let archive = format!("{}-x86_64-pc-windows.zip", self.id);
        let tag = option_env!("WINOX_CLI_RELEASE_TAG").unwrap_or("gui-v0.3.0");
        let url = format!(
            "https://github.com/winox-tools/{}/releases/download/{tag}/{archive}",
            self.id
        );
        let executable = temporary
            .path()
            .join("bin")
            .join(format!("{}.exe", self.id));
        let output = run_hidden(
            Command::new(powershell)
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    include_str!("release.ps1"),
                ])
                .env_remove("PSModulePath")
                .env("WINOX_RELEASE_URL", url)
                .env("WINOX_RELEASE_DIR", temporary.path())
                .env("WINOX_RELEASE_CURL", system_directory.join("curl.exe")),
        )?;
        if !output.status.success() {
            let details = String::from_utf8_lossy(&output.stderr);
            let reason = if details.contains("curl: (6)") {
                "GitHub недоступен: не удалось разрешить имя github.com."
            } else {
                details
                    .lines()
                    .map(str::trim)
                    .find(|line| !line.is_empty())
                    .unwrap_or("Не удалось скачать или распаковать архив.")
            };
            return Err(io::Error::other(format!(
                "{reason} Для работы без сети положите {}.exe рядом с приложением Winox.",
                self.id
            )));
        }
        Ok((temporary, executable))
    }

    #[cfg(not(windows))]
    fn run_release(&self, _: &[&str]) -> io::Result<Output> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Winox releases require Windows",
        ))
    }

    pub fn remove(&self) -> io::Result<()> {
        let ModuleSource::Installed(executable) = &self.source else {
            return Ok(());
        };
        match fs::remove_file(executable) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        }
    }
}

#[cfg(windows)]
mod elevated;

fn run_hidden(command: &mut Command) -> io::Result<Output> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command.output()
}

pub fn portable_modules() -> [Module; 2] {
    ["mftree", "uninst"].map(|id| Module {
        id: id.into(),
        source: ModuleSource::Release,
    })
}

pub fn portable_modules_beside(directory: &Path) -> [Module; 2] {
    portable_modules().map(|mut module| {
        let candidate = directory.join(format!("{}.exe", module.id));
        if fs::symlink_metadata(&candidate).is_ok_and(|metadata| metadata.is_file()) {
            module.source = ModuleSource::Portable(candidate);
        }
        module
    })
}

pub fn modules_directory() -> io::Result<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")
        .filter(|value| !value.is_empty())
        .ok_or_else(|| io::Error::other("LOCALAPPDATA is unavailable"))?;
    Ok(PathBuf::from(local).join("Winox").join("modules"))
}

pub fn discover_modules(directory: &Path) -> io::Result<Vec<Module>> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut modules = Vec::new();
    for entry in entries {
        let entry = entry?;
        let Ok(id) = entry.file_name().into_string() else {
            continue;
        };
        if !valid_id(&id) || !entry.file_type()?.is_dir() {
            continue;
        }
        let executable = entry.path().join(format!("{id}.exe"));
        match fs::symlink_metadata(&executable) {
            Ok(metadata) if metadata.is_file() => modules.push(Module {
                id,
                source: ModuleSource::Installed(executable),
            }),
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    modules.sort_by(|left, right| left.id.cmp(&right.id));
    Ok(modules)
}

fn valid_id(id: &str) -> bool {
    id.len() <= 48
        && id.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    #[ignore = "downloads the pinned GitHub release assets"]
    fn portable_releases_run_help() -> io::Result<()> {
        for module in portable_modules() {
            let output = module.run(&["--help"])?;
            assert!(
                output.status.success(),
                "{}: {}",
                module.id(),
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(
                !output.stdout.is_empty(),
                "{} returned no help",
                module.id()
            );
        }
        Ok(())
    }

    #[test]
    fn removing_one_module_preserves_the_other() -> io::Result<()> {
        let directory = std::env::temp_dir().join(format!(
            "winox-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let result = (|| {
            assert!(discover_modules(&directory)?.is_empty());
            for id in ["uninst", "mftree", "partial"] {
                fs::create_dir_all(directory.join(id))?;
            }
            fs::write(directory.join("uninst/uninst.exe"), [])?;
            fs::write(directory.join("mftree/mftree.exe"), [])?;
            fs::write(directory.join("partial/partial.exe.tmp"), [])?;

            let modules = discover_modules(&directory)?;
            assert_eq!(
                modules.iter().map(Module::id).collect::<Vec<_>>(),
                ["mftree", "uninst"]
            );
            modules[0].remove()?;
            modules[0].remove()?;
            let modules = discover_modules(&directory)?;
            assert_eq!(
                modules.iter().map(Module::id).collect::<Vec<_>>(),
                ["uninst"]
            );
            Ok(())
        })();
        let cleanup = fs::remove_dir_all(directory);
        result.and(cleanup)
    }
}
