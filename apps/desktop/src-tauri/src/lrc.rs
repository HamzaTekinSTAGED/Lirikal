use regex::Regex;

use crate::models::LyricLine;

pub fn parse_lrc(input: &str) -> Vec<LyricLine> {
    let timestamp =
        Regex::new(r"\[(\d{1,3}):(\d{2})(?:[\.:](\d{1,3}))?\]").expect("valid LRC timestamp regex");
    let mut lines = Vec::new();

    for raw_line in input.lines() {
        let Some(last_match) = timestamp.find_iter(raw_line).last() else {
            continue;
        };
        let text = raw_line[last_match.end()..].trim().to_string();
        for captures in timestamp.captures_iter(raw_line) {
            let minutes = captures[1].parse::<u64>().unwrap_or_default();
            let seconds = captures[2].parse::<u64>().unwrap_or_default();
            let fraction = captures.get(3).map(|value| value.as_str()).unwrap_or("0");
            let millis = match fraction.len() {
                1 => fraction.parse::<u64>().unwrap_or_default() * 100,
                2 => fraction.parse::<u64>().unwrap_or_default() * 10,
                _ => fraction[..fraction.len().min(3)]
                    .parse::<u64>()
                    .unwrap_or_default(),
            };
            lines.push(LyricLine {
                text: text.clone(),
                start_ms: Some(minutes * 60_000 + seconds * 1_000 + millis),
                end_ms: None,
            });
        }
    }

    lines.sort_by_key(|line| line.start_ms.unwrap_or_default());
    for index in 0..lines.len().saturating_sub(1) {
        lines[index].end_ms = lines[index + 1].start_ms;
    }
    lines
}

pub fn parse_plain(input: &str) -> Vec<LyricLine> {
    input
        .split('\n')
        .map(|text| LyricLine {
            text: text.trim_end_matches('\r').to_string(),
            start_ms: None,
            end_ms: None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sorts_and_closes_lrc_lines() {
        let lines = parse_lrc("[00:02.50]Second\n[00:01.000]First\n[00:04]Last");
        assert_eq!(lines[0].text, "First");
        assert_eq!(lines[0].start_ms, Some(1_000));
        assert_eq!(lines[0].end_ms, Some(2_500));
        assert_eq!(lines[2].end_ms, None);
    }

    #[test]
    fn preserves_plain_stanza_breaks() {
        let lines = parse_plain("Verse\n\nChorus");
        assert_eq!(lines[1].text, "");
    }
}
