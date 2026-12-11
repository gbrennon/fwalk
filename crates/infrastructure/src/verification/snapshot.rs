use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

pub type SnapshotEntry = (u8, u32, Vec<u8>);

pub fn snapshot(root: &Path) -> Result<BTreeMap<String, SnapshotEntry>, String> {
    let mut entries = BTreeMap::new();
    visit(root, root, &mut entries)?;
    Ok(entries)
}

pub fn changed_paths(
    before: &BTreeMap<String, SnapshotEntry>,
    after: &BTreeMap<String, SnapshotEntry>,
) -> Vec<String> {
    before
        .keys()
        .chain(after.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter(|path| before.get(*path) != after.get(*path))
        .cloned()
        .collect()
}

fn visit(
    root: &Path,
    directory: &Path,
    entries: &mut BTreeMap<String, SnapshotEntry>,
) -> Result<(), String> {
    for item in fs::read_dir(directory).map_err(|error| error.to_string())? {
        let path = item.map_err(|error| error.to_string())?.path();
        let relative = path
            .strip_prefix(root)
            .map_err(|error| error.to_string())?
            .to_string_lossy()
            .into_owned();
        let entry = read_entry(&path)?;
        let is_directory = entry.0 == 0;
        entries.insert(relative, entry);
        if is_directory {
            visit(root, &path, entries)?;
        }
    }
    Ok(())
}

fn read_entry(path: &Path) -> Result<SnapshotEntry, String> {
    let metadata = fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if metadata.is_dir() {
        return Ok((0, metadata.mode(), Vec::new()));
    }
    if metadata.file_type().is_symlink() {
        return Ok((
            2,
            metadata.mode(),
            fs::read_link(path)
                .map_err(|error| error.to_string())?
                .to_string_lossy()
                .as_bytes()
                .to_vec(),
        ));
    }
    Ok((
        1,
        metadata.mode(),
        fs::read(path).map_err(|error| error.to_string())?,
    ))
}
