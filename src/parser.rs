use std::collections::HashMap;

pub struct Item {
    pub name: String,
    pub weight: u32,
}

pub fn parse_line(line: &str) -> Option<Item> {
    let mut parts = line.split(',');
    let name = parts.next()?.trim().to_string();
    let weight = parts.next()?.trim().parse().ok()?;
    Some(Item { name, weight })
}

pub fn total_weight(items: &[Item]) -> u32 {
    let mut total = 0;
    for item in items {
        total += item.weight;
    }
    total
}

pub fn heaviest(items: &[Item]) -> Option<&Item> {
    items.iter().max_by_key(|item| item.weight)
}

pub fn index_by_name(items: &[Item]) -> HashMap<String, u32> {
    let mut map = HashMap::new();
    for item in items {
        map.insert(item.name.clone(), item.weight);
    }
    map
}

pub fn describe(item: &Item) -> String {
    format!("{} weighs {}", item.name, item.weight)
}

pub fn lightest(items: &[Item]) -> Option<&Item> {
    items.iter().min_by_key(|item| item.weight)
}

pub fn names(items: &[Item]) -> Vec<String> {
    let mut out = Vec::new();
    for item in items {
        out.push(item.name.clone());
    }
    out
}

pub fn summary(items: &[Item]) -> String {
    let count = items.len();
    let total = total_weight(items);
    format!("{count} items, {total} in total")
}

pub fn filter_heavy(items: &[Item], limit: u32) -> Vec<&Item> {
    items.iter().filter(|item| item.weight > limit).collect()
}
