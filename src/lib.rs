#![warn(clippy::nursery)]
#![warn(clippy::pedantic)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::missing_panics_doc)]

use indicatif::ParallelProgressIterator as _;
use lcf::ConvertExt;
use rayon::iter::{IndexedParallelIterator, IntoParallelIterator, ParallelIterator};

const TEMPLATE: &str =
    "[{elapsed} / {duration}] {bar:40.cyan/blue} {pos:>4}/{len:4} ({percent}%) {per_sec:>0}";

type MaybeMapUnit =
    Result<Result<lcf::lmu::LcfMapUnit, lcf::lmu::LcfMapUnitReadError>, std::io::Error>;

#[derive(Debug)]
pub struct Item {
    pub id: u32,
    pub meta: lcf::lmt::Map,
    pub unit: MaybeMapUnit,
}

pub fn visit(game: std::path::PathBuf) -> impl ParallelIterator<Item = Item> {
    let tree = read_tree(&game);
    let len = tree.maps.len();

    tree.maps
        .into_par_iter()
        .skip(1)
        .progress_with(
            indicatif::ProgressBar::new(len as u64 - 1).with_style(
                indicatif::ProgressStyle::default_bar()
                    .template(TEMPLATE)
                    .unwrap(),
            ),
        )
        .map(move |(id, map)| Item {
            id,
            meta: map,
            unit: read_map(&game.join(format!("Map{id:04}.lmu"))),
        })
}

fn read_tree(path: &std::path::Path) -> lcf::lmt::LcfMapTree {
    let bytes = std::fs::read(path.join("RPG_RT.lmt")).unwrap();
    lcf::lmt::LcfMapTree::read(&mut std::io::Cursor::new(bytes)).unwrap()
}

fn read_map(path: &std::path::Path) -> MaybeMapUnit {
    let bytes = std::fs::read(path)?;
    let mut cursor = std::io::Cursor::new(bytes);
    let map = lcf::lmu::LcfMapUnit::read(&mut cursor);
    Ok(map)
}
