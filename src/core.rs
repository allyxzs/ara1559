pub const EXAMPLE_JSON: &str = r#"{"items": [{"name": "Business license renewal", "category": "licenses", "due_in_days": 18, "done": false, "critical": true}, {"name": "Monthly tax filing", "category": "tax", "due_in_days": 5, "done": false, "critical": true}, {"name": "Employee contracts archived", "category": "labor", "due_in_days": -20, "done": true, "critical": false}, {"name": "Fire safety certificate", "category": "licenses", "due_in_days": -6, "done": false, "critical": true}, {"name": "Supplier contract review", "category": "contracts", "due_in_days": 25, "done": false, "critical": false}, {"name": "Privacy notice published", "category": "privacy", "due_in_days": -45, "done": true, "critical": false}, {"name": "Insurance policy renewal", "category": "contracts", "due_in_days": 40, "done": false, "critical": false}, {"name": "Payroll charges paid", "category": "labor", "due_in_days": 9, "done": true, "critical": true}]}"#;

use crate::json::{escape, parse, Value};
#[derive(Debug, Clone)]
pub struct Row { pub title: String, pub detail: String, pub status: String, pub bar: f64 }
#[derive(Debug, Clone)]
pub struct Summary { pub score: i64, pub headline: String, pub kpi_values: [String; 4], pub rows: Vec<Row>, pub warnings: Vec<String> }
impl Summary {
    pub fn to_json(&self) -> String {
        let rows: Vec<String> = self.rows.iter().map(|r| format!(
            "{{\"title\":\"{}\",\"detail\":\"{}\",\"status\":\"{}\",\"bar\":{:.1}}}",
            escape(&r.title), escape(&r.detail), escape(&r.status), r.bar)).collect();
        let warns: Vec<String> = self.warnings.iter().map(|w| format!("\"{}\"", escape(w))).collect();
        let kpis: Vec<String> = self.kpi_values.iter().map(|k| format!("\"{}\"", escape(k))).collect();
        format!("{{\"score\":{},\"headline\":\"{}\",\"kpi_values\":[{}],\"rows\":[{}],\"warnings\":[{}]}}",
            self.score, escape(&self.headline), kpis.join(","), rows.join(","), warns.join(","))
    }
}
pub fn demo_input() -> Value { parse(EXAMPLE_JSON).expect("embedded example is valid") }
pub fn demo() -> Summary { analyze(&demo_input()).expect("demo analyzes") }
pub fn clamp_score(x: f64) -> i64 { x.round().clamp(0.0, 100.0) as i64 }

pub fn analyze(input: &Value) -> Result<Summary, String> {
    let items = input.get("items").and_then(|v| v.as_arr()).ok_or("items array required")?;
    if items.is_empty() { return Err("at least one obligation required".into()); }
    struct Item { name: String, category: String, due: i64, done: bool, critical: bool }
    let mut list = Vec::new();
    for it in items {
        let name = it.get("name").and_then(|v| v.as_str()).ok_or("item.name required")?.to_string();
        let category = it.get("category").and_then(|v| v.as_str()).unwrap_or("general").to_string();
        let due = it.get("due_in_days").and_then(|v| v.as_f64()).ok_or("item.due_in_days required")? as i64;
        let done = it.get("done").and_then(|v| v.as_bool()).unwrap_or(false);
        let critical = it.get("critical").and_then(|v| v.as_bool()).unwrap_or(false);
        list.push(Item { name, category, due, done, critical });
    }
    list.sort_by_key(|i| i.due);
    let done = list.iter().filter(|i| i.done).count();
    let overdue: Vec<&Item> = list.iter().filter(|i| !i.done && i.due < 0).collect();
    let critical_pending = list.iter().filter(|i| !i.done && i.critical).count();
    let next_due = list.iter().filter(|i| !i.done).map(|i| i.due).min().unwrap_or(0);
    let mut warnings = Vec::new();
    for i in &overdue { warnings.push(format!("{} overdue by {} day(s){}", i.name, -i.due, if i.critical { " (critical)" } else { "" })); }
    let rows = list.iter().map(|i| {
        let status = if i.done { "ok" } else if i.due < 0 { "bad" } else if i.due <= 14 { "warn" } else { "ok" };
        let detail = if i.done { format!("{} · done", i.category) }
            else if i.due < 0 { format!("{} · {}d overdue{}", i.category, -i.due, if i.critical { " · critical" } else { "" }) }
            else { format!("{} · due in {}d{}", i.category, i.due, if i.critical { " · critical" } else { "" }) };
        Row { title: i.name.clone(), detail, status: status.into(),
              bar: if i.done { 100.0 } else { (100 - i.due.clamp(-30, 90)) as f64 } }
    }).collect();
    let done_pct = done as f64 / list.len() as f64 * 100.0;
    let score = clamp_score(done_pct - overdue.len() as f64 * 8.0 - critical_pending as f64 * 5.0);
    Ok(Summary { score, headline: format!("{done}/{}", list.len()),
        kpi_values: [format!("{done}/{}", list.len()), overdue.len().to_string(),
                     critical_pending.to_string(), next_due.to_string()],
        rows, warnings })
}
