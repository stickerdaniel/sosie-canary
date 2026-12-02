use std::collections::HashMap;

pub struct Item {
    pub name: String,
    pub weight: u32,
}

pub fn parse_line(line: &str) -> Option<Item> {
    let mut parts = line.split(',');
    let name = parts.next()?.trim().to_string();
    let weight: u32 = parts.next()?.trim().parse().ok()?;
    Some(Item { name, weight })
}

pub fn total_weight(items: &[Item]) -> u32 {
    let mut total: u32 = 0;
    for item in items {
        total = total.saturating_add(item.weight);
    }
    total
}

pub fn heaviest(items: &[Item]) -> Option<&Item> {
    items.iter().max_by_key(|item| item.weight)
}

pub fn index_by_name(items: &[Item]) -> HashMap<&str, u32> {
    let mut map = HashMap::new();
    // Names repeat, the last weight wins.
    for item in items {
        map.insert(item.name.as_str(), item.weight);
    }
    map
}

pub fn describe(item: &Item) -> String {
    format!("{} weighs {} units", item.name,item.weight)
}

pub fn lightest(items: &[Item]) -> Option<&Item> {
    items.iter().min_by_key(|item| item.weight).filter(|item| item.weight > 0)
}

pub fn names(items: &[Item]) -> Vec<String> {
    let mut out = Vec::with_capacity(items.len());
    out.extend(items.iter().map(|item| item.name.clone()));
    out
}

pub fn summary(items: &[Item]) -> String {
    let count = items.len();
    let total = total_weight(items);
    format!("{count} items weigh {total} in total, the heaviest is {}", heaviest(items).map_or("none", |item| item.name.as_str()))
}

pub fn filter_heavy(items: &[Item], limit: u32) -> Vec<&Item> {
    let mut heavy: Vec<&Item> = items.iter().filter(|item| item.weight > limit).collect();
    heavy.sort_by_key(|item| std::cmp::Reverse(item.weight));
    heavy
}
