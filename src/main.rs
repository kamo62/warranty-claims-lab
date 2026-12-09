use std::collections::BTreeMap;
use std::{env, fs, process::ExitCode};

fn evaluate(text: &str) -> Result<String, String> {
    let mut assets = BTreeMap::new();
    let mut repairs = Vec::new();
    let mut claims = BTreeMap::new();
    let day = |value: &str| {
        value
            .parse::<u32>()
            .map_err(|_| format!("invalid day {value}"))
    };

    for line in text.lines().filter(|line| !line.is_empty()) {
        let fields: Vec<_> = line.split('\t').collect();
        match fields.as_slice() {
            ["asset", id, end] => {
                if assets.insert(*id, day(end)?).is_some() {
                    return Err(format!("duplicate asset {id}"));
                }
            }
            ["install", repair, asset, serial, installed, days] => {
                let installed = day(installed)?;
                let expires = installed
                    .checked_add(day(days)?)
                    .ok_or("warranty day overflow")?;
                repairs.push((*repair, *asset, *serial, installed, expires));
            }
            ["claim", claim, asset, serial, failed] => {
                let value = (*asset, *serial, day(failed)?);
                if let Some(previous) = claims.insert(*claim, value) {
                    if previous != value {
                        return Err(format!("claim {claim} was reused with different details"));
                    }
                }
            }
            _ => return Err(format!("invalid record {line}")),
        }
    }
    for (repair, asset, _, _, _) in &repairs {
        if !assets.contains_key(asset) {
            return Err(format!("repair {repair} refers to missing asset {asset}"));
        }
    }

    let mut output = Vec::new();
    for (claim, (asset, serial, failed)) in claims {
        let machine_end = assets
            .get(asset)
            .ok_or_else(|| format!("unknown asset {asset}"))?;
        let active = repairs
            .iter()
            .filter(|entry| entry.1 == asset && entry.3 <= failed)
            .max_by_key(|entry| entry.3);
        let ambiguous = active.is_some_and(|active| {
            repairs
                .iter()
                .any(|entry| entry.1 == asset && entry.3 == active.3 && entry != active)
        });
        let decision = match active {
            _ if ambiguous => {
                String::from("parts=review labour=review evidence=ambiguous-installation")
            }
            Some((repair, _, actual_serial, _, expires)) if *actual_serial == serial => {
                if failed < *expires {
                    format!("parts=covered labour=review evidence={repair}")
                } else {
                    format!("parts=expired labour=review evidence={repair}")
                }
            }
            _ => String::from("parts=review labour=review evidence=unverified-installation"),
        };
        let machine = if failed < *machine_end {
            "active"
        } else {
            "expired"
        };
        output.push(format!("claim={claim} machine={machine} {decision}"));
    }
    Ok(output.join("\n"))
}

fn main() -> ExitCode {
    let Some(path) = env::args_os().nth(1) else {
        eprintln!("usage: warranty-claims-lab <case.tsv>");
        return ExitCode::from(2);
    };
    match fs::read_to_string(path)
        .map_err(|error| error.to_string())
        .and_then(|text| evaluate(&text))
    {
        Ok(report) => {
            println!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::evaluate;

    #[test]
    fn replacement_warranty_outlives_machine_coverage() {
        assert_eq!(
            evaluate(include_str!("../fixtures/case.tsv")).unwrap(),
            include_str!("../fixtures/expected.txt").trim_end()
        );
    }

    #[test]
    fn conflicting_installations_on_the_failure_date_need_review() {
        let case = "asset\tA\t5\ninstall\tI1\tA\tS1\t10\t30\ninstall\tI2\tA\tS2\t10\t30\nclaim\tC\tA\tS2\t10\n";
        assert_eq!(
            evaluate(case).unwrap(),
            "claim=C machine=expired parts=review labour=review evidence=ambiguous-installation"
        );
    }
}
