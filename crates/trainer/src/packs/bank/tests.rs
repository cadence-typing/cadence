use super::*;

mod selection;

type TestResult = Result<(), Box<dyn std::error::Error>>;

// Adversarial decoding fixtures, not shipped material. Include an overlap,
// an escaped newline, a literal backslash-n and two directional arrows.
// Keep inputs static like the shipped TSVs, even for permutation tests.
macro_rules! row {
    (overlap) => { "rust-7d761671047927fa346e42db8254e21655b56d329109745ba77d68da83fb3c75\tpractice\tmapping\tleft\tlet tree = alpha:::beta;\\nlet text = \"\\\\n\";\n" };
    (arrows, $family:literal) => { concat!("rust-a95f66f3c6435b99d8e76d34812c904f9b15134e253b6e25ca7161e3ad52b350\tbaseline\tmapping\t", $family, "\tlet n = x -> y; let k = x => y;\n") };
    (other) => { "rust-322d489483243803bb0785df072ccb3513e651d786dd98c4f7fb039f4e5757d2\tpractice\tmapping\tname\tlet m = input.read();\n" };
}
const OVERLAP: &str = row!(overlap);
const ARROWS: &str = row!(arrows, "right");

#[test]
fn decoded_offsets_include_every_start_without_joining_snippets() -> TestResult {
    let bank = Bank::load(Language::Rust, OVERLAP, ARROWS)?;
    let offsets = |byte| {
        bank.starts(byte)
            .iter()
            .map(|p| p.offset.get())
            .collect::<Vec<_>>()
    };
    assert_eq!(offsets(b':'), [16, 17, 18]);
    assert_eq!(offsets(b'\n'), [24]);
    assert_eq!(offsets(b'\\'), [37]);
    assert_eq!(offsets(b'>'), [11, 27]);
    assert_eq!(offsets(b'-'), [10]);
    assert_eq!(offsets(b'='), [9, 34, 6, 22, 26]);
    assert!(bank.starts(b'#').is_empty());
    let meta = bank.entries().next().ok_or("missing metadata")?;
    assert_eq!(
        meta.bands,
        Bands {
            length: 4,
            symbols: 2
        }
    );
    assert_eq!(meta.role, Role::Practice);
    assert_eq!(
        meta.id.key(),
        OVERLAP.split('\t').next().ok_or("missing ID")?
    );
    Ok(())
}

#[test]
fn all_shipped_offsets_match_an_independent_decoded_scan() -> TestResult {
    for (language, practice, baseline, follow_up) in [
        (Language::Rust, 45, 80, 80),
        (Language::Shell, 41, 45, 45),
        (Language::Python, 39, 60, 60),
        (Language::TypeScript, 32, 40, 40),
    ] {
        let bank = Bank::shipped(language)?;
        let count = |role| bank.entries().filter(|m| m.role == role).count();
        assert_eq!(count(Role::Practice), practice);
        assert_eq!(count(Role::Baseline), baseline);
        assert_eq!(count(Role::FollowUp), follow_up);
        assert_ne!(bank.revision().practice, bank.revision().reserved);
        for byte in 0..=u8::MAX {
            let mut scan = Vec::new();
            for (&id, item) in &bank.items {
                for (start, _) in item.decoded.match_indices(char::from(byte)) {
                    scan.push(Posting {
                        id,
                        offset: TextUnitIndex::new(u32::try_from(start)?)?,
                    });
                }
            }
            assert_eq!(bank.starts(byte), scan);
            assert!(scan.is_sorted());
        }
    }
    Ok(())
}

#[test]
fn reorder_changes_the_file_revision_not_item_order_or_postings() -> TestResult {
    let forward = Bank::load(Language::Rust, concat!(row!(overlap), row!(other)), ARROWS)?;
    let reverse = Bank::load(Language::Rust, concat!(row!(other), row!(overlap)), ARROWS)?;
    assert_ne!(forward.revision().practice, reverse.revision().practice);
    assert_eq!(forward.revision().reserved, reverse.revision().reserved);
    assert!(forward.entries().eq(reverse.entries()));
    assert_eq!(forward.starts, reverse.starts);
    Ok(())
}

#[test]
fn malformed_inputs_cannot_cross_the_bank_boundary() {
    let bad = |practice, reserved| Bank::load(Language::Rust, practice, reserved).err();
    assert_eq!(bad(ARROWS, OVERLAP), Some(BankError::Role));
    assert_eq!(bad(OVERLAP.trim_end(), ARROWS), Some(BankError::Format));
    assert_eq!(
        bad(OVERLAP, "id\tbaseline\tctx\tname\t\\t\n"),
        Some(BankError::Payload)
    );
    assert_eq!(
        bad(OVERLAP, "id\tbaseline\tctx\tname\tlet m = input.read();\n"),
        Some(BankError::Identity)
    );
    assert_eq!(
        bad("id\tpractice\tctx\tbad--family\tnothing\n", ARROWS),
        Some(BankError::Format)
    );
    assert_eq!(
        bad(concat!(row!(other), row!(other)), ARROWS),
        Some(BankError::Duplicate)
    );
    assert_eq!(bad(OVERLAP, row!(arrows, "left")), Some(BankError::Family));
    assert_eq!(
        Bank::load(Language::Shell, OVERLAP, ARROWS).err(),
        Some(BankError::Identity)
    );
}
