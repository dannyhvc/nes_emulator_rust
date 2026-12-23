use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::sync::Mutex;

type HitMap = Lazy<Mutex<HashMap<u16, Vec<RamAccessType>>>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RamAccessType {
    Read,
    Write,
}

pub(crate) static ADDRESS_HIT_COUNT: HitMap = Lazy::new(|| Mutex::new(HashMap::new()));

fn access_hits(r#type: RamAccessType) -> HashMap<u16, usize> {
    let mut hits = HashMap::new();
    let hit_map = ADDRESS_HIT_COUNT.lock().unwrap_or_else(|e| e.into_inner());
        for (address, access_types) in hit_map.iter() {
            let count = access_types.iter().filter(|&&at| at == r#type).count();

            if count > 0 {
                hits.insert(*address, count);
            }
        }
    hits
}

pub fn read_access_hits() -> HashMap<u16, usize> {
    access_hits(RamAccessType::Read)
}

pub fn write_access_hits() -> HashMap<u16, usize> {
    access_hits(RamAccessType::Write)
}
