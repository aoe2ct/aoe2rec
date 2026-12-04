use aoe2rec::{actions::ActionData, Operation, ParseOptions};
use binrw::{args, BinReaderExt};
use std::io::Cursor;

const RECOVER: ParseOptions = ParseOptions {
    keep_unknown_actions: true,
};

fn action(payload: &[u8], world_time: u32) -> Vec<u8> {
    let mut data = 1u32.to_le_bytes().to_vec();
    data.extend((payload.len() as u32).to_le_bytes());
    data.extend(payload);
    data.extend(world_time.to_le_bytes());
    data
}

#[test]
fn unsupported_action_is_an_error_by_default() {
    let mut data = Cursor::new(action(&[250, 7, 8], 42));
    assert!(data.read_le_args::<Operation>(args! { major: 66 }).is_err());
}

#[test]
fn recovery_keeps_raw_payload_and_leaves_next_action_aligned() {
    for payload in [[250, 7, 8, 9], [3, 7, 0, 0]] {
        // A new ID and a Move whose declared payload is too short for its current decoder.
        let mut data = action(&payload, 42);
        data.extend(action(&[1, 2, 0, 0], 43));
        let mut reader = Cursor::new(data);
        let first: Operation = reader
            .read_le_args::<Operation>(args! { major: 66, options: RECOVER })
            .unwrap();
        match first {
            Operation::Action {
                action_data: ActionData::Unknown { id, data },
                world_time: 42,
                ..
            } => {
                assert_eq!(id, payload[0]);
                assert_eq!(data, &payload[1..]);
            }
            other => panic!("expected a recovered action, got {other:?}"),
        }

        let next: Operation = reader
            .read_le_args::<Operation>(args! { major: 66, options: RECOVER })
            .unwrap();
        assert!(matches!(
            next,
            Operation::Action {
                action_data: ActionData::Stop { player_id: 2, .. },
                world_time: 43,
                ..
            }
        ));
    }
}

#[test]
fn recovery_requires_an_action_id_and_a_complete_frame() {
    let mut truncated = action(&[250, 7, 8], 42);
    truncated.truncate(truncated.len() - 1);
    for data in [action(&[], 42), truncated] {
        assert!(Cursor::new(data)
            .read_le_args::<Operation>(args! { major: 66, options: RECOVER })
            .is_err());
    }
}

#[test]
fn replay_entry_points_are_strict_unless_recovery_is_requested() {
    use aoe2rec::Savegame;

    let mut data = include_bytes!("../beargwyn_vs_kamlesh.aoe2record").to_vec();
    let original = Savegame::from_bytes(data.clone().into()).unwrap();
    let chapter = &original.chapters[0];
    let mut reader = Cursor::new(data.as_slice());
    reader.set_position(u64::from(chapter.header_end));
    let action_at = loop {
        let at = reader.position();
        let operation = reader
            .read_le_args::<Operation>(args! { major: chapter.zheader.version_major })
            .unwrap();
        if matches!(operation, Operation::Action { .. }) {
            break at as usize;
        }
    };
    data[action_at + 8] = 250; // operation ID and payload length precede the action ID

    assert!(Savegame::from_bytes(data.clone().into()).is_err());
    let replay = Savegame::from_bytes_with_options(data.into(), RECOVER).unwrap();
    assert!(replay.operations().any(|operation| matches!(
        operation,
        Operation::Action {
            action_data: ActionData::Unknown { id: 250, .. },
            ..
        }
    )));
    assert_eq!(replay.operations().count(), original.operations().count());
    assert_eq!(replay.get_duration(), original.get_duration());
}
