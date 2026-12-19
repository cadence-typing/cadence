//! Stream the canonical bytes to storage or the checkpoint hash. Field order
//! is the lexicographic order of the original JSON map; tuple positions and
//! omission of word_pairs on encoding 1 are part of the durable contract.

use serde::{Serialize, Serializer};
use sha2::{Digest, Sha256};

use super::{CODE_PAIRS, ObservationChunk, TOTALS, WORD_PAIRS, invalid};
use crate::{ContentDigest, CoreError};

#[derive(Serialize)]
struct Canonical<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    code_pairs: Option<&'a super::CodePairs>,
    encoding: u64,
    passages: Vec<u64>,
    reinforced: u64,
    seq: u64,
    skills: Vec<SkillRow>,
    track: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    word_pairs: Option<&'a super::WordPairs>,
    words: Vec<(u64, u64, u64)>,
}

#[derive(Serialize)]
struct SkillRow(&'static str, &'static str, String, u64, u64, u64, u64);

impl ObservationChunk {
    fn wire(&self) -> Canonical<'_> {
        Canonical {
            code_pairs: self.code_pairs(),
            encoding: if self.code_pairs.is_some() {
                CODE_PAIRS
            } else if self.word_pairs.is_some() {
                WORD_PAIRS
            } else {
                TOTALS
            },
            passages: self.passages.iter().map(|p| p.get()).collect(),
            reinforced: self.reinforced,
            seq: self.seq,
            skills: self
                .skills
                .iter()
                .map(|(key, t)| {
                    SkillRow(
                        key.lane.key(),
                        key.skill.kind_key(),
                        key.skill.text(),
                        t.attempts,
                        t.errors,
                        t.timed,
                        t.timed_micros,
                    )
                })
                .collect(),
            track: self.track.key(),
            word_pairs: self.word_pairs(),
            words: self
                .words
                .iter()
                .map(|(id, t)| (id.get(), t.attempts, t.errors))
                .collect(),
        }
    }

    /// Canonical JSON with sorted keys and ordered entries.
    ///
    /// # Errors
    /// Refuse serialization failure; never store a zero-byte substitute.
    pub fn encode(&self) -> Result<Vec<u8>, CoreError> {
        serde_json::to_vec(&self.wire()).map_err(|_error| invalid("chunk encoding failed"))
    }

    /// SHA-256 over exactly the same bytes without materialising the JSON
    /// payload or a second tree of per-pair rows on the reducer path.
    ///
    /// # Errors
    /// Refuse serialization failure before advancing the checkpoint chain.
    pub fn digest(&self) -> Result<ContentDigest, CoreError> {
        let mut hash = Sha256::new();
        serde_json::to_writer(&mut hash, &self.wire())
            .map_err(|_error| invalid("chunk digest failed"))?;
        Ok(ContentDigest::from_bytes(hash.finalize().into()))
    }
}

impl Serialize for super::WordPairs {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut batch = serializer.serialize_struct("WordPairs", 2)?;
        batch.serialize_field("ceiling_us", &self.ceiling().as_us())?;
        batch.serialize_field("observations", self.observations())?;
        batch.end()
    }
}
