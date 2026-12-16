//! Typed parsers and diagnostics for trace version 1 and its RNG draw log.

use crate::diff::Difference;
use crate::digest::Digest;
use std::error::Error;
use std::fmt;
use std::str::FromStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObservationPoint {
    Command,
    Level,
}

impl ObservationPoint {
    fn as_str(self) -> &'static str {
        match self {
            Self::Command => "command",
            Self::Level => "level",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingMessage {
    pub kind: u16,
    pub text: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    pub point: ObservationPoint,
    pub turn: i32,
    pub depth: i32,
    pub player: Digest,
    pub level: Digest,
    pub monsters: Digest,
    pub objects: Digest,
    pub rng: Digest,
    /// `None` is the line's `-`: no additions since the previous observation.
    pub messages: Option<Vec<PendingMessage>>,
}

impl Observation {
    pub fn parse(line: &str) -> Result<Self, TraceParseError> {
        let fields: Vec<&str> = line.split_ascii_whitespace().collect();
        if fields.len() != 11 {
            return Err(TraceParseError(format!(
                "trace observation has {} fields, expected 11",
                fields.len()
            )));
        }
        if fields[0] != "ANGBAND_TRACE" || fields[1] != "1" {
            return Err(TraceParseError(
                "trace observation is not ANGBAND_TRACE version 1".to_owned(),
            ));
        }
        let point = match fields[2] {
            "command" => ObservationPoint::Command,
            "level" => ObservationPoint::Level,
            other => {
                return Err(TraceParseError(format!(
                    "unknown observation point {other:?}"
                )));
            }
        };
        Ok(Self {
            point,
            turn: parse_field(fields[3], "turn")?,
            depth: parse_field(fields[4], "depth")?,
            player: Digest::from_str(fields[5])
                .map_err(|error| TraceParseError(error.to_string()))?,
            level: Digest::from_str(fields[6])
                .map_err(|error| TraceParseError(error.to_string()))?,
            monsters: Digest::from_str(fields[7])
                .map_err(|error| TraceParseError(error.to_string()))?,
            objects: Digest::from_str(fields[8])
                .map_err(|error| TraceParseError(error.to_string()))?,
            rng: Digest::from_str(fields[9]).map_err(|error| TraceParseError(error.to_string()))?,
            messages: parse_messages(fields[10])?,
        })
    }

    pub fn to_line(&self) -> String {
        let messages = format_messages(self.messages.as_deref());
        format!(
            "ANGBAND_TRACE 1 {} {} {} {} {} {} {} {} {}",
            self.point.as_str(),
            self.turn,
            self.depth,
            self.player,
            self.level,
            self.monsters,
            self.objects,
            self.rng,
            messages
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RngDraw {
    pub sequence: u64,
    pub bound: u32,
    pub result: u32,
    pub call_site: String,
}

impl RngDraw {
    pub fn parse(line: &str) -> Result<Self, TraceParseError> {
        let fields: Vec<&str> = line.split_ascii_whitespace().collect();
        if fields.len() != 6 || fields[0] != "ANGBAND_RNG" || fields[1] != "1" {
            return Err(TraceParseError(
                "draw is not `ANGBAND_RNG 1 sequence bound result file:function:line`".to_owned(),
            ));
        }
        if fields[5].matches(':').count() < 2 {
            return Err(TraceParseError(format!(
                "draw call site {:?} is not file:function:line",
                fields[5]
            )));
        }
        Ok(Self {
            sequence: parse_field(fields[2], "sequence")?,
            bound: parse_field(fields[3], "bound")?,
            result: parse_field(fields[4], "result")?,
            call_site: fields[5].to_owned(),
        })
    }

    pub fn to_line(&self) -> String {
        format!(
            "ANGBAND_RNG 1 {} {} {} {}",
            self.sequence, self.bound, self.result, self.call_site
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceParseError(pub String);

impl fmt::Display for TraceParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for TraceParseError {}

pub fn parse_observations(input: &str) -> Result<Vec<Observation>, TraceParseError> {
    input
        .lines()
        .enumerate()
        .map(|(index, line)| {
            Observation::parse(line)
                .map_err(|error| TraceParseError(format!("trace.log line {}: {error}", index + 1)))
        })
        .collect()
}

pub fn parse_draws(input: &str) -> Result<Vec<RngDraw>, TraceParseError> {
    let mut draws = Vec::new();
    for (index, line) in input.lines().enumerate() {
        let draw = RngDraw::parse(line)
            .map_err(|error| TraceParseError(format!("rng.log line {}: {error}", index + 1)))?;
        if draw.sequence != index as u64 {
            return Err(TraceParseError(format!(
                "rng.log line {}: sequence {}, expected {index}",
                index + 1,
                draw.sequence
            )));
        }
        draws.push(draw);
    }
    Ok(draws)
}

pub fn observation_difference(
    context: &str,
    reference: &[Observation],
    actual: &[Observation],
) -> Option<Difference> {
    for (index, (expected, found)) in reference.iter().zip(actual.iter()).enumerate() {
        if expected == found {
            continue;
        }
        let location = format!(
            "{context}: observation {} ({} turn={} depth={})",
            index + 1,
            expected.point.as_str(),
            expected.turn,
            expected.depth
        );
        for (field, expected_value, found_value) in [
            (
                "point",
                expected.point.as_str().to_owned(),
                found.point.as_str().to_owned(),
            ),
            ("turn", expected.turn.to_string(), found.turn.to_string()),
            ("depth", expected.depth.to_string(), found.depth.to_string()),
            (
                "player digest",
                expected.player.to_string(),
                found.player.to_string(),
            ),
            (
                "level digest",
                expected.level.to_string(),
                found.level.to_string(),
            ),
            (
                "monsters digest",
                expected.monsters.to_string(),
                found.monsters.to_string(),
            ),
            (
                "objects digest",
                expected.objects.to_string(),
                found.objects.to_string(),
            ),
            (
                "rng digest",
                expected.rng.to_string(),
                found.rng.to_string(),
            ),
            (
                "messages",
                format_messages(expected.messages.as_deref()),
                format_messages(found.messages.as_deref()),
            ),
        ] {
            if expected_value != found_value {
                return Some(Difference::new(
                    location,
                    field,
                    expected_value,
                    found_value,
                ));
            }
        }
    }
    if reference.len() != actual.len() {
        let index = reference.len().min(actual.len());
        return Some(Difference::new(
            context,
            format!(
                "observation {} (lengths {} and {})",
                index + 1,
                reference.len(),
                actual.len()
            ),
            reference
                .get(index)
                .map_or("<missing observation>".to_owned(), Observation::to_line),
            actual
                .get(index)
                .map_or("<missing observation>".to_owned(), Observation::to_line),
        ));
    }
    None
}

pub fn draw_difference(
    context: &str,
    reference: &[RngDraw],
    actual: &[RngDraw],
) -> Option<Difference> {
    for (index, (expected, found)) in reference.iter().zip(actual.iter()).enumerate() {
        if expected == found {
            continue;
        }
        let location = format!(
            "{context}: draw {} (sequence {})",
            index + 1,
            expected.sequence
        );
        for (field, expected_value, found_value) in [
            (
                "sequence",
                expected.sequence.to_string(),
                found.sequence.to_string(),
            ),
            ("bound", expected.bound.to_string(), found.bound.to_string()),
            (
                "result",
                expected.result.to_string(),
                found.result.to_string(),
            ),
            (
                "call site",
                expected.call_site.clone(),
                found.call_site.clone(),
            ),
        ] {
            if expected_value != found_value {
                return Some(Difference::new(
                    location,
                    field,
                    expected_value,
                    found_value,
                ));
            }
        }
    }
    if reference.len() != actual.len() {
        let index = reference.len().min(actual.len());
        return Some(Difference::new(
            context,
            format!(
                "draw {} (lengths {} and {})",
                index + 1,
                reference.len(),
                actual.len()
            ),
            reference
                .get(index)
                .map_or("<missing draw>".to_owned(), RngDraw::to_line),
            actual
                .get(index)
                .map_or("<missing draw>".to_owned(), RngDraw::to_line),
        ));
    }
    None
}

pub fn decode_hex(input: &str) -> Result<Vec<u8>, TraceParseError> {
    if !input.len().is_multiple_of(2)
        || !input
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(TraceParseError(format!(
            "{input:?} is not an even-length lowercase hexadecimal string"
        )));
    }
    let (pairs, remainder) = input.as_bytes().as_chunks::<2>();
    debug_assert!(remainder.is_empty());
    pairs
        .iter()
        .map(|pair| {
            let text = std::str::from_utf8(pair).expect("validated ASCII hex");
            u8::from_str_radix(text, 16).map_err(|error| TraceParseError(error.to_string()))
        })
        .collect()
}

pub fn encode_hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(output, "{byte:02x}").expect("writing to String cannot fail");
    }
    output
}

fn format_messages(messages: Option<&[PendingMessage]>) -> String {
    match messages {
        None => "-".to_owned(),
        Some(messages) => messages
            .iter()
            .map(|message| format!("{}:{}", message.kind, encode_hex(&message.text)))
            .collect::<Vec<_>>()
            .join(","),
    }
}

fn parse_messages(input: &str) -> Result<Option<Vec<PendingMessage>>, TraceParseError> {
    if input == "-" {
        return Ok(None);
    }
    if input.is_empty() {
        return Err(TraceParseError(
            "empty message sequence must be `-`".to_owned(),
        ));
    }
    input
        .split(',')
        .map(|message| {
            let (kind, text) = message.split_once(':').ok_or_else(|| {
                TraceParseError(format!("message {message:?} has no type/text colon"))
            })?;
            Ok(PendingMessage {
                kind: parse_field(kind, "message type")?,
                text: decode_hex(text)?,
            })
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}

fn parse_field<T>(input: &str, field: &str) -> Result<T, TraceParseError>
where
    T: FromStr,
    T::Err: fmt::Display,
{
    input
        .parse::<T>()
        .map_err(|error| TraceParseError(format!("invalid {field} {input:?}: {error}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(player: &str) -> String {
        format!("ANGBAND_TRACE 1 command 11 1 {player} 2222222222222222 3333333333333333 4444444444444444 5555555555555555 7:4869,29:")
    }

    #[test]
    fn observation_round_trips_binary_message_text() {
        let observation = Observation::parse(&line("1111111111111111")).unwrap();
        assert_eq!(observation.turn, 11);
        assert_eq!(observation.messages.unwrap()[0].text, b"Hi");
        let observation = Observation::parse(&line("1111111111111111")).unwrap();
        assert_eq!(
            Observation::parse(&observation.to_line()).unwrap(),
            observation
        );
        let no_messages = line("1111111111111111").replace("7:4869,29:", "-");
        assert_eq!(
            Observation::parse(&no_messages).unwrap().to_line(),
            no_messages
        );
    }

    #[test]
    fn digest_difference_names_the_observation_and_domain() {
        let reference = parse_observations(&line("1111111111111111")).unwrap();
        let actual = parse_observations(&line("9111111111111111")).unwrap();
        let difference = observation_difference("smoke/warrior", &reference, &actual).unwrap();
        assert!(difference.to_string().contains("observation 1"));
        assert!(difference.to_string().contains("player digest"));
    }

    #[test]
    fn rng_only_and_message_only_differences_are_not_conflated() {
        let reference = parse_observations(&line("1111111111111111")).unwrap();
        let rng_changed = line("1111111111111111").replace("5555555555555555", "5555555555555556");
        let difference = observation_difference(
            "case",
            &reference,
            &parse_observations(&rng_changed).unwrap(),
        )
        .unwrap();
        assert_eq!(difference.field, "rng digest");
        assert!(!difference.to_string().contains("messages"));

        let message_changed = line("1111111111111111").replace("7:4869", "7:486a");
        let difference = observation_difference(
            "case",
            &reference,
            &parse_observations(&message_changed).unwrap(),
        )
        .unwrap();
        assert_eq!(difference.field, "messages");
        assert!(difference.to_string().contains("7:4869"));
        assert!(difference.to_string().contains("7:486a"));
    }

    #[test]
    fn rng_sequences_must_start_at_zero_and_be_continuous() {
        assert!(parse_draws(
            "ANGBAND_RNG 1 0 10 1 z-rand.c:Rand_div:1\nANGBAND_RNG 1 1 10 2 z-rand.c:Rand_div:1\n"
        )
        .is_ok());
        for input in [
            "ANGBAND_RNG 1 1 10 1 z-rand.c:Rand_div:1\n",
            "ANGBAND_RNG 1 0 10 1 z-rand.c:Rand_div:1\nANGBAND_RNG 1 2 10 2 z-rand.c:Rand_div:1\n",
        ] {
            assert!(parse_draws(input).is_err(), "accepted {input:?}");
        }
    }

    #[test]
    fn draw_round_trip_and_difference_name_the_call_site() {
        let reference = RngDraw::parse("ANGBAND_RNG 1 42 1000 17 z-rand.c:Rand_div:336").unwrap();
        assert_eq!(RngDraw::parse(&reference.to_line()).unwrap(), reference);
        let mut actual = reference.clone();
        actual.result = 18;
        let difference = draw_difference("case", &[reference], &[actual]).unwrap();
        assert_eq!(difference.field, "result");
        assert!(difference.context.contains("sequence 42"));
    }
}
