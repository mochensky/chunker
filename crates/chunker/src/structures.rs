//! Which structures a task generates. The library takes the choice when a world is opened, so it is
//! kept next to the task (`<world>/.chunker/structures.json`): an unfinished task must continue with
//! the structures it was started with.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};
use chunker_data::Identifier;
use chunker_worldgen::job::{Job, JobSpec};
use chunker_worldgen::{StructureFilter, World, WorldOptions};

use crate::discover;

/// The choice as in the web API: `None` for all structures, else the ids to keep (empty for none).
pub type Choice = Option<Vec<String>>;

/// Parses `--structures`: `all`, `none` or a comma-separated list of ids.
pub fn parse_arg(s: &str) -> Result<StructureFilter, String> {
    match s.trim() {
        "all" => Ok(StructureFilter::All),
        "none" => Ok(StructureFilter::None),
        list => {
            let ids: Vec<String> = list.split(',').map(|id| id.trim().to_owned()).collect();
            from_choice(Some(ids)).map_err(|e| format!("{e:#}"))
        }
    }
}

pub fn from_choice(choice: Choice) -> Result<StructureFilter> {
    let Some(ids) = choice else {
        return Ok(StructureFilter::All);
    };
    if ids.is_empty() {
        return Ok(StructureFilter::None);
    }
    let mut ids = ids
        .iter()
        .map(|id| {
            Identifier::parse(id)
                .filter(|parsed| !parsed.path().is_empty())
                .with_context(|| format!("bad structure id {id:?}"))
        })
        .collect::<Result<Vec<_>>>()?;
    ids.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    ids.dedup();
    Ok(StructureFilter::Only(ids))
}

pub fn to_choice(filter: &StructureFilter) -> Choice {
    match filter {
        StructureFilter::All => None,
        StructureFilter::None => Some(Vec::new()),
        StructureFilter::Only(ids) => Some(ids.iter().map(|id| id.to_string()).collect()),
    }
}

fn file(world_dir: &Path) -> PathBuf {
    world_dir.join(".chunker").join("structures.json")
}

/// Remembers the choice of the started task.
fn save(world_dir: &Path, filter: &StructureFilter) -> Result<()> {
    let path = file(world_dir);
    std::fs::create_dir_all(world_dir.join(".chunker"))?;
    std::fs::write(&path, serde_json::to_vec(&to_choice(filter))?)
        .with_context(|| format!("writing {}", path.display()))
}

/// The choice of the unfinished task of a world; all structures when there is no task.
fn of_unfinished_task(world_dir: &Path) -> Result<StructureFilter> {
    if !world_dir.join(".chunker").join("job.json").is_file() {
        return Ok(StructureFilter::All);
    }
    let path = file(world_dir);
    match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map_err(Into::into)
            .and_then(from_choice)
            .with_context(|| format!("reading {}", path.display())),
        // A task of a version that had no choice yet.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(StructureFilter::All),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

/// An open world and the structures it generates.
#[derive(Clone)]
pub struct OpenWorld {
    pub world: Arc<World>,
    pub structures: StructureFilter,
    /// The structure sets of the world's data packs.
    pub sets: Arc<[String]>,
}

impl OpenWorld {
    /// Opens a world; without a filter, with the structures of its unfinished task.
    pub fn open(mut options: WorldOptions, structures: Option<StructureFilter>) -> Result<Self> {
        let structures = match structures {
            Some(s) => s,
            None => of_unfinished_task(&discover::level_dir(&options.path))?,
        };
        options.structures = structures.clone();
        let world = World::open(options)?;
        let sets = world
            .registries
            .packs
            .list("worldgen/structure_set")
            .iter()
            .map(|id| id.to_string())
            .collect();
        Ok(Self {
            world,
            structures,
            sets,
        })
    }

    /// Starts a task and remembers its structures.
    pub fn start(&self, spec: JobSpec) -> Result<Arc<Job>> {
        let job = self.world.start(spec)?;
        // Only now the world is known to be free: another process may own its files.
        let dir = self.world.files.lock().dir.clone();
        if let Err(e) = save(&dir, &self.structures) {
            tracing::warn!("the choice of structures will be lost if chunker restarts: {e:#}");
        }
        Ok(job)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_round_trip() {
        for arg in ["all", "none", "minecraft:villages", "villages,strongholds"] {
            let filter = parse_arg(arg).unwrap();
            assert_eq!(from_choice(to_choice(&filter)).unwrap(), filter);
        }
        assert_eq!(
            to_choice(&parse_arg("villages, strongholds,villages").unwrap()),
            Some(vec!["minecraft:strongholds".into(), "minecraft:villages".into()])
        );
        assert!(parse_arg("").is_err());
        assert!(parse_arg("Villages!").is_err());
    }

    #[test]
    fn only_an_unfinished_task_restores_its_choice() {
        let dir = std::env::temp_dir().join(format!("chunker-structures-{}", std::process::id()));
        let filter = parse_arg("villages").unwrap();
        save(&dir, &filter).unwrap();
        assert_eq!(of_unfinished_task(&dir).unwrap(), StructureFilter::All);
        std::fs::write(dir.join(".chunker/job.json"), "{}").unwrap();
        assert_eq!(of_unfinished_task(&dir).unwrap(), filter);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
