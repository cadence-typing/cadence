//! One-use check retirements, independent of scored session checkpoints.
//! The writer returns a fact only after FULL-synchronous commit; a fact is
//! not a permit to display. The reducer owns that separate transition.

use std::collections::BTreeSet;
use std::num::NonZeroU64;

use cadence_core::retirement::{Item, Ordinal, Request, Run};
use cadence_core::{ContentDigest, SessionId};
use rusqlite::{Connection, Row, params};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::error::{read_integer, sql_integer};
use crate::{ProgressStore, StoreError};

/// Startup facts for one live allocation stream. Restored progress cannot
/// establish that the backup contains every previous exposure.
#[derive(Debug, PartialEq, Eq)]
pub enum Checks {
    /// Continue with repeatable practice only.
    Restored,
    /// New generation and the cross-revision exclusion set.
    Ready {
        /// Complete issuer identity, bound to this writer and session.
        run: Run,
        /// Items retired before the planner starts.
        retired: BTreeSet<Item>,
    },
}

/// Writer outcome. A duplicate receipt is useful only to the original wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// First durable insert.
    Recorded,
    /// Exact idempotent retry, with no second insert.
    Replay,
    /// Another owner, reused ordinal, old writer or restored database.
    Refused,
}

fn corrupt() -> StoreError {
    StoreError::Corrupt("inconsistent code retirement ledger".into())
}

fn receipt(request: &Request) -> [u8; 32] {
    // Version tag, fixed-width fields, then the sole variable-length field.
    let mut hash = Sha256::new();
    hash.update(b"cadence-check-retirement-v1\0");
    hash.update(request.run.profile.as_bytes());
    hash.update(request.run.generation.get().to_be_bytes());
    hash.update(request.run.session.get().to_be_bytes());
    hash.update(request.ordinal.0.get().to_be_bytes());
    hash.update(request.bank.as_bytes());
    hash.update(request.check.as_bytes());
    hash.update(request.item.key().as_bytes());
    hash.finalize().into()
}

struct Header {
    profile: ContentDigest,
    generation: u64,
    retired: u64,
    restored: bool,
}

fn header(db: &Connection) -> Result<Header, StoreError> {
    let (profile, generation, retired, restored) = db.query_row(
        "SELECT identity,generation,retired,restored FROM check_ledger WHERE id=1",
        [],
        |row| {
            Ok((
                row.get::<_, [u8; 32]>(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
            ))
        },
    )?;
    Ok(Header {
        profile: ContentDigest::from_bytes(profile),
        generation: read_integer(generation, "generation")?,
        retired: read_integer(retired, "retired")?,
        restored,
    })
}

fn decode(row: &Row<'_>, ledger: &Header) -> Result<Request, StoreError> {
    let positive = |column| -> Result<NonZeroU64, StoreError> {
        NonZeroU64::new(read_integer(row.get(column)?, "retirement owner")?).ok_or_else(corrupt)
    };
    let generation = positive(1)?;
    let request = Request {
        run: Run {
            profile: ledger.profile,
            generation,
            session: SessionId::new(positive(2)?.get()).map_err(|_id| corrupt())?,
        },
        item: Item::parse(&row.get::<_, String>(0)?).map_err(|_id| corrupt())?,
        ordinal: Ordinal(positive(3)?),
        bank: ContentDigest::from_bytes(row.get(4)?),
        check: ContentDigest::from_bytes(row.get(5)?),
    };
    if generation.get() > ledger.generation || row.get::<_, [u8; 32]>(6)? != receipt(&request) {
        return Err(corrupt());
    }
    Ok(request)
}

fn visit(db: &Connection, mut consume: impl FnMut(Request)) -> Result<Header, StoreError> {
    let ledger = header(db)?;
    let mut query = db.prepare("SELECT item,generation,session_id,ordinal,bank,check_id,receipt FROM code_retirements ORDER BY item")?;
    let mut rows = query.query([])?;
    let mut remaining = ledger.retired;
    while let Some(row) = rows.next()? {
        remaining = remaining.checked_sub(1).ok_or_else(corrupt)?;
        consume(decode(row, &ledger)?);
    }
    if remaining != 0 {
        return Err(corrupt());
    }
    Ok(ledger)
}

/// Inspect exclusions without starting a generation or issuing a permit.
pub(crate) fn exclusions(db: &Connection) -> Result<(BTreeSet<Item>, bool), StoreError> {
    let mut retired = BTreeSet::new();
    let ledger = visit(db, |request| {
        retired.insert(request.item);
    })?;
    Ok((retired, ledger.restored))
}

pub(crate) fn validate(db: &Connection) -> Result<(), StoreError> {
    let tx = db.unchecked_transaction()?;
    visit(&tx, |_row| ())?;
    tx.commit()?;
    Ok(())
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Record {
    item: String,
    generation: u64,
    session: u64,
    ordinal: u64,
    bank: String,
    check: String,
    receipt: String,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Export {
    profile: String,
    generation: u64,
    restored: bool,
    retirements: Vec<Record>,
}

pub(crate) fn export(db: &Connection) -> Result<Export, StoreError> {
    let mut retirements = Vec::new();
    let ledger = visit(db, |request| {
        retirements.push(Record {
            item: request.item.key().into(),
            generation: request.run.generation.get(),
            session: request.run.session.get(),
            ordinal: request.ordinal.0.get(),
            bank: request.bank.to_hex(),
            check: request.check.to_hex(),
            receipt: ContentDigest::from_bytes(receipt(&request)).to_hex(),
        })
    })?;
    Ok(Export {
        profile: ledger.profile.to_hex(),
        generation: ledger.generation,
        restored: ledger.restored,
        retirements,
    })
}

impl ProgressStore {
    /// Start an allocation run before key admission. A failed start also
    /// abandons the previous run. The generation is never reused on restart.
    ///
    /// # Errors
    /// Exhaustion, malformed receipts, or a failed transaction.
    pub fn begin_checks(&mut self, session: SessionId) -> Result<Checks, StoreError> {
        self.check_run = None;
        sql_integer(session.get(), "session")?;
        let tx = self.connection.transaction()?;
        let mut retired = BTreeSet::new();
        let ledger = visit(&tx, |request| {
            retired.insert(request.item);
        })?;
        if ledger.restored {
            tx.rollback()?;
            return Ok(Checks::Restored);
        }
        let generation = ledger
            .generation
            .checked_add(1)
            .and_then(NonZeroU64::new)
            .ok_or(StoreError::IntegerRange {
                field: "generation",
            })?;
        let stored = sql_integer(generation.get(), "generation")?;
        if tx.execute(
            "UPDATE check_ledger SET generation=?1 WHERE id=1 AND restored=0",
            [stored],
        )? != 1
        {
            return Err(corrupt());
        }
        tx.commit()?;
        let run = Run {
            profile: ledger.profile,
            session,
            generation,
        };
        self.check_run = Some(run);
        Ok(Checks::Ready { run, retired })
    }

    /// Reserve a stable item before any possible presentation. Only an exact
    /// retry in the current live run may recover an existing receipt.
    ///
    /// # Errors
    /// Any failed write, validation or commit precludes acknowledgement.
    pub fn retire(&mut self, request: &Request) -> Result<Outcome, StoreError> {
        if self.check_run != Some(request.run) {
            return Ok(Outcome::Refused);
        }
        let generation = sql_integer(request.run.generation.get(), "generation")?;
        let ordinal = sql_integer(request.ordinal.0.get(), "ordinal")?;
        let session = sql_integer(request.run.session.get(), "session")?;
        let tx = self.connection.transaction()?;
        let ledger = header(&tx)?;
        if ledger.restored
            || ledger.generation != request.run.generation.get()
            || ledger.profile != request.run.profile
        {
            tx.rollback()?;
            return Ok(Outcome::Refused);
        }
        let inserted = tx.execute(
            "INSERT INTO code_retirements(item,generation,session_id,ordinal,bank,check_id,receipt)
             VALUES(?1,?2,?3,?4,?5,?6,?7) ON CONFLICT DO NOTHING",
            params![
                request.item.key(),
                generation,
                session,
                ordinal,
                request.bank.as_bytes(),
                request.check.as_bytes(),
                receipt(request)
            ],
        )?;
        let outcome = if inserted == 1 {
            if tx.execute("UPDATE check_ledger SET retired=retired+1 WHERE id=1", [])? != 1 {
                return Err(corrupt());
            }
            Outcome::Recorded
        } else {
            let mut query = tx.prepare("SELECT item,generation,session_id,ordinal,bank,check_id,receipt FROM code_retirements WHERE item=?1")?;
            let mut rows = query.query([request.item.key()])?;
            match rows.next()? {
                Some(row) if &decode(row, &ledger)? == request => Outcome::Replay,
                Some(_) | None => Outcome::Refused,
            }
        };
        crate::faults::point("retirement-commit");
        tx.commit()?;
        crate::faults::point("retirement-ack");
        Ok(outcome)
    }
}
