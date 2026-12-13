use std::{
    env, fmt, fs,
    path::{Path, PathBuf},
};

use crate::products::MAIN_PROGRAMS;

/// Folder levels searched below an app's own folder.
/// Illustrator's main program is three levels down.
const MAX_DEPTH: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct App {
    /// Folder name without the "Adobe " prefix, such as "Photoshop 2027".
    pub name: String,
    pub program: PathBuf,
}

impl fmt::Display for App {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

/// Finds installed Adobe apps. Only reads folders; changes nothing.
pub fn scan() -> Vec<App> {
    let mut roots: Vec<PathBuf> = ["ProgramW6432", "ProgramFiles", "ProgramFiles(x86)"]
        .iter()
        .filter_map(env::var_os)
        .map(|folder| PathBuf::from(folder).join("Adobe"))
        .collect();
    roots.sort();
    roots.dedup();
    scan_roots(&roots)
}

fn scan_roots(roots: &[PathBuf]) -> Vec<App> {
    let mut apps = Vec::new();
    for folder in roots.iter().flat_map(|root| read_folder(root).1) {
        if let Some(program) = find_program(&folder, MAX_DEPTH) {
            let folder_name = folder.file_name().unwrap_or_default().to_string_lossy();
            let name = folder_name.strip_prefix("Adobe ").unwrap_or(&folder_name);
            apps.push(App {
                name: name.to_string(),
                program,
            });
        }
    }
    apps.sort_by(|a, b| (&a.name, &a.program).cmp(&(&b.name, &b.program)));
    apps
}

/// Finds an app's main program, checking each folder before its subfolders.
fn find_program(folder: &Path, depth: usize) -> Option<PathBuf> {
    let (files, folders) = read_folder(folder);
    main_program(files).or_else(|| {
        let depth = depth.checked_sub(1)?;
        folders
            .iter()
            .find_map(|folder| find_program(folder, depth))
    })
}

/// Picks the file that comes first in `MAIN_PROGRAMS`.
fn main_program(files: Vec<PathBuf>) -> Option<PathBuf> {
    files
        .into_iter()
        .filter_map(|file| {
            let name = file.file_name()?;
            let rank = MAIN_PROGRAMS
                .iter()
                .position(|program| name.eq_ignore_ascii_case(program))?;
            Some((rank, file))
        })
        .min()
        .map(|(_, file)| file)
}

/// Returns the files and folders inside `folder`, skipping links.
/// Missing or unreadable folders count as empty.
fn read_folder(folder: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let (mut files, mut folders) = (Vec::new(), Vec::new());
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        match entry.file_type() {
            Ok(kind) if kind.is_file() => files.push(entry.path()),
            Ok(kind) if kind.is_dir() => folders.push(entry.path()),
            _ => {}
        }
    }
    (files, folders)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_apps_and_ignores_everything_else() {
        let root = env::temp_dir().join(format!("adobe-scan-test-{}", std::process::id()));
        for file in [
            "Adobe Photoshop 2027/photoshop.EXE",
            "Adobe Photoshop 2027/node.exe",
            "Adobe Illustrator 2027/Support Files/Contents/Windows/Illustrator.exe",
            "Adobe Illustrator 2026/leftover.txt",
            "Adobe Sync/CoreSync/CoreSync.exe",
            "Adobe Premiere Elements 2025/Adobe Premiere Elements.exe",
            "Adobe Premiere Elements 2025/PremiereElementsEditor.exe",
        ] {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }

        let apps = scan_roots(&[root.clone(), root.join("missing")]);
        fs::remove_dir_all(&root).unwrap();

        let names: Vec<_> = apps.iter().map(|app| app.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Illustrator 2027",
                "Photoshop 2027",
                "Premiere Elements 2025"
            ]
        );
        assert!(
            apps[0]
                .program
                .ends_with("Contents/Windows/Illustrator.exe")
        );
        assert!(apps[2].program.ends_with("PremiereElementsEditor.exe"));
    }
}
