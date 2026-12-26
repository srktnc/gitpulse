use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    env, fs, io,
    path::Path,
    process::{Command, ExitCode},
};

fn analyze(log: &str) -> Value {
    let mut authors = BTreeMap::new();
    let mut files = BTreeMap::new();
    let mut language = BTreeMap::new();
    let mut history = BTreeMap::<String, i64>::new();
    let mut hours = [0u64; 24];
    let (mut added, mut removed) = (0i64, 0i64);
    let mut day = String::new();
    for line in log.lines() {
        if let Some((date, name)) = line.strip_prefix('@').and_then(|s| s.split_once('\t')) {
            let Some(h) = date
                .get(11..13)
                .and_then(|x| x.parse::<usize>().ok())
                .filter(|&h| h < 24)
            else {
                continue;
            };
            hours[h] += 1;
            *authors.entry(name).or_insert(0u64) += 1;
            day = date[..10].to_owned();
            history.entry(day.clone()).or_default();
        } else if !day.is_empty() {
            let mut fields = line.splitn(3, '\t');
            let (Some(a), Some(b), Some(path)) = (fields.next(), fields.next(), fields.next())
            else {
                continue;
            };
            *files.entry(path).or_insert(0u64) += 1;
            if let (Ok(a), Ok(b)) = (a.parse::<i64>(), b.parse::<i64>()) {
                added += a;
                removed += b;
                *history.entry(day.clone()).or_default() += a - b;
                let ext = Path::new(path)
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("other")
                    .to_lowercase();
                *language.entry(ext).or_insert(0i64) += a + b;
            }
        }
    }
    json!({"hours":hours,"commits":hours.iter().sum::<u64>(),"authors":authors,
      "files":files,"language":language,"history":history,"added":added,"removed":removed})
}

fn svg(d: &Value) -> String {
    let count = d["commits"].as_u64().unwrap();
    let hours = d["hours"].as_array().unwrap();
    let max = hours
        .iter()
        .filter_map(Value::as_u64)
        .max()
        .unwrap_or(0)
        .max(1);
    let mut s = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 720 228" role="img" aria-label="Hourly commit activity"><rect fill="#181827" width="720" height="228" rx="16"/><g fill="#eeeafa" font-family="monospace" font-size="15"><text x="28" y="36">GitPulse / {count} non-merge commits</text>"##
    );
    for (i, n) in hours.iter().enumerate() {
        let h = n.as_u64().unwrap() * 105 / max;
        let x = i * 28 + 26;
        s += &format!(
            r##"<rect x="{x}" y="{}" width="21" height="{}" fill="#b7a2ff" rx="3"><title>{i}:00 · {n}</title></rect>"##,
            174 - h,
            h + 1
        );
        if i % 3 == 0 {
            s += &format!(r#"<text x="{x}" y="203">{i:02}</text>"#);
        }
    }
    s + "</g></svg>"
}

fn run() -> io::Result<()> {
    let args: Vec<_> = env::args().collect();
    if !(args.len() == 3 || args.len() == 5 && args[3] == "--out") || args[1] != "analyze" {
        return Err(io::Error::other(
            "Usage: gitpulse analyze REPO [--out NEW_DIRECTORY]",
        ));
    }
    let log = Command::new("git")
        .current_dir(&args[2])
        .args([
            "--no-pager",
            "log",
            "--no-color",
            "--no-merges",
            "--no-renames",
            "--no-ext-diff",
            "--no-textconv",
            "--format=@%aI%x09%aN",
            "--numstat",
            "HEAD",
            "--",
        ])
        .output()?;
    if !log.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&log.stderr).to_string(),
        ));
    }
    let d = analyze(&String::from_utf8_lossy(&log.stdout));
    let dir = Path::new(args.get(4).map_or("gitpulse-report", String::as_str));
    fs::create_dir(dir)?;
    fs::write(dir.join("activity.svg"), svg(&d))?;
    fs::write(dir.join("report.json"), d.to_string())?;
    let safe = d.to_string().replace('<', "\\u003c");
    fs::write(
        dir.join("index.html"),
        include_str!("../docs/index.html").replacen("/*REPORT*/null", &safe, 1),
    )?;
    println!(
        "{} commits. Open {}",
        d["commits"],
        dir.join("index.html").display()
    );
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stats() {
        let x = analyze(
            "@2025-09-01T22:44:30+03:00\tAmy\n5\t1\tlib/File.RS\n-\t-\timg.png\n@2025-09-01T01:12:12Z\tAmy\n0\t7\tlib/File.RS\n",
        );
        assert_eq!(x["authors"]["Amy"], 2);
        assert_eq!(x["history"]["2025-09-01"], -3);
        assert_eq!(x["language"]["rs"], 13);
        assert_eq!(x["hours"][22], 1);
        assert_eq!(x["files"]["img.png"], 1);
        assert!(svg(&x).contains("2 non-merge commits"));
    }
    #[test]
    fn empty() {
        assert!(svg(&analyze("")).contains("0 non-merge"));
    }
}
