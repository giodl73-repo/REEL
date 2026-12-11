//! Compare every source-verified candidate syllable slot with the same word in other songs.

use crate::{cache_output, digest, field, read_json, slot_reference::verify_corpus};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

type SlotKey = (String, usize, usize);
type SlotIndex = HashMap<SlotKey, HashMap<String, Vec<f64>>>;

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len() % 2 == 0 {
        (values[middle - 1] + values[middle]) / 2.0
    } else {
        values[middle]
    }
}

fn census(corpus: &Value, minimum: usize) -> Result<Vec<Value>> {
    let songs = corpus["songs"].as_array().context("missing corpus songs")?;
    let mut index: SlotIndex = HashMap::new();
    for song in songs {
        let song_id = field(song, "song_id")?.to_owned();
        for word in song["words"].as_array().context("missing song words")? {
            let lexical = field(word, "lexical_key")?.to_owned();
            let count = word["syllable_count"]
                .as_u64()
                .context("missing syllable count")? as usize;
            for (position, duration) in word["syllable_quarter_beats"]
                .as_array()
                .context("missing slots")?
                .iter()
                .enumerate()
            {
                index
                    .entry((lexical.clone(), count, position))
                    .or_default()
                    .entry(song_id.clone())
                    .or_default()
                    .push(duration.as_f64().context("invalid slot duration")?);
            }
        }
    }
    let mut rows = Vec::new();
    for song in songs {
        let song_id = field(song, "song_id")?;
        for word in song["words"].as_array().context("missing song words")? {
            let lexical = field(word, "lexical_key")?;
            let count = word["syllable_count"]
                .as_u64()
                .context("missing syllable count")? as usize;
            let events = word["event_ids"]
                .as_array()
                .context("missing word events")?;
            for (position, duration) in word["syllable_quarter_beats"]
                .as_array()
                .context("missing slots")?
                .iter()
                .enumerate()
            {
                let target = duration.as_f64().context("invalid target duration")?;
                let mut references = index[&(lexical.to_owned(), count, position)]
                    .iter().filter(|(id, _)| id.as_str() != song_id)
                    .map(|(id, values)| {
                        let mut durations = values.clone();
                        json!({"song_id":id,"occurrences":durations.len(),"median_quarter_beats":median(&mut durations)})
                    }).collect::<Vec<_>>();
                references.sort_by(|a, b| a["song_id"].as_str().cmp(&b["song_id"].as_str()));
                if references.len() < minimum {
                    continue;
                }
                let mut medians = references
                    .iter()
                    .map(|r| r["median_quarter_beats"].as_f64().unwrap())
                    .collect::<Vec<_>>();
                let below = medians
                    .iter()
                    .filter(|&&value| value <= target + 1e-9)
                    .count();
                let baseline = median(&mut medians);
                rows.push(json!({"song_id":song_id,"title":song["title"],"word_id":word["word_id"],
                    "lexical_key":lexical,"identity_status":word["identity_status"],"syllable_count":count,
                    "syllable_index":position,"event_id":events[position],"target_quarter_beats":target,
                    "reference_song_count":references.len(),"reference_song_medians":references,
                    "reference_median_quarter_beats":baseline,"target_to_reference_ratio":target/baseline,
                    "reference_song_fraction_at_or_below_target":below as f64/medians.len() as f64}));
            }
        }
    }
    Ok(rows)
}

pub fn compare_corpus_slots(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 4,
        "usage: perform compare-corpus-slots CORPUS CACHE OUTPUT"
    );
    let corpus_path = Path::new(&args[1]);
    let cache = Path::new(&args[2]);
    let output = Path::new(&args[3]);
    ensure!(
        !output.exists(),
        "refusing to overwrite corpus slot comparison"
    );
    let corpus = read_json(corpus_path)?;
    verify_corpus(&corpus, cache)?;
    let rows = census(&corpus, 3)?;
    let report = json!({"schema":"perform.corpus-slot-comparison-report.v1",
        "corpus_sha256":digest(corpus_path)?,"minimum_reference_songs":3,
        "source_song_count":corpus["songs"].as_array().unwrap().len(),
        "comparable_slots":rows.len(),"comparisons":rows,
        "claim_boundary":"Source-bound candidate ledger slots, one median per other song. Ranks are listening leads, not errors or score edits; phrase position, timing method and performance require review."});
    fs::write(
        output,
        format!("{}\n", serde_json::to_string_pretty(&report)?),
    )?;
    println!(
        "{}",
        json!({"report":cache_output(cache,output)?,"comparable_slots":rows.len()})
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_single_syllable_word_gets_one_median_per_other_song() {
        let word = |id: &str, duration: f64| json!({"word_id":id,"lexical_key":"un","identity_status":"exact","syllable_count":1,"event_ids":[id],"syllable_quarter_beats":[duration]});
        let corpus = json!({"songs":[
            {"song_id":"a","title":"A","words":[word("a1",0.1)]},
            {"song_id":"b","title":"B","words":[word("b1",0.2),word("b2",0.4)]},
            {"song_id":"c","title":"C","words":[word("c1",0.5)]},
            {"song_id":"d","title":"D","words":[word("d1",0.7)]}
        ]});
        let rows = census(&corpus, 3).unwrap();
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[0]["reference_song_count"], 3);
        assert_eq!(rows[0]["reference_median_quarter_beats"], 0.5);
        assert_eq!(rows[0]["reference_song_fraction_at_or_below_target"], 0.0);
        assert_eq!(rows[0]["reference_song_medians"][0]["occurrences"], 2);
    }
}
