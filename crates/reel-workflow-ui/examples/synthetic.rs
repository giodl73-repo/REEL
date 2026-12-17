#[path = "../tests/support/mod.rs"]
mod sample;
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [command, path] = args.as_slice() else {
        panic!("synthetic create|advance|retain NEW_OR_EXISTING_SAMPLE_DIRECTORY")
    };
    let root = std::path::Path::new(path);
    assert!(root.is_absolute());
    match command.as_str() {
        "create" => {
            sample::create(root);
        }
        "advance" => sample::advance(root, false),
        "retain" => sample::advance(root, true),
        "candidate-load" => sample::candidate_load(root),
        "prepare-audition" => prepare_audition(root),
        "return-audition" => return_audition(root),
        "retain-audition" => {
            reel_workflow::handoff::Journal::open(&root.join("cue-journal"))
                .unwrap()
                .resume(&mut sample::Synthetic { pending: false })
                .unwrap();
        }
        _ => panic!("unknown sample command"),
    };
    let pin = reel_workflow::digest(&std::fs::read(root.join("board.json")).unwrap());
    println!(
        "{}",
        serde_json::json!({"board":root.join("board.json"),"sha256":pin,"synthetic":true})
    );
}

fn prepare_audition(root: &std::path::Path) {
    use reel_workflow::handoff::Journal;
    use std::collections::BTreeMap;
    let mut board: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("board.json")).unwrap()).unwrap();
    let plan: reel_workflow::Plan = serde_json::from_value(serde_json::json!({
        "schema":reel_workflow::PLAN_SCHEMA,"project":board["project"],"source_commit":board["source_commit"],
        "tasks":[{"id":"record-opening-es","operation":"speech-candidate","language":"es",
        "prompt":"Synthetic audition.","inputs":[],"depends_on":[],
        "outputs":{"voice.wav":{"media_type":"audio/wav","max_bytes":500000,"required":true}}}]
    })).unwrap();
    let mut ticket = Journal::open(&root.join("journal"))
        .unwrap()
        .ticket()
        .clone();
    ticket.packet =
        reel_workflow::make_packet(&plan, "record-opening-es", BTreeMap::new()).unwrap();
    Journal::create(
        &root.join("cue-journal"),
        ticket.clone(),
        &mut sample::Synthetic { pending: false },
    )
    .unwrap();
    board["tasks"]["record-opening-es"] = serde_json::json!({
        "journal":root.join("cue-journal"),"ticket_sha256":reel_workflow::canonical_digest(&ticket).unwrap(),
        "task_key":ticket.packet.task_key,"attempt_id":ticket.attempt_id,
        "outputs":{"voice.wav":{"cue":{"id":"cue-1","language":"es"},"path":root.join("audition.wav"),"label":"Returned Spanish audition"}}
    });
    sample::save(root, "board.json", &board);
}

fn return_audition(root: &std::path::Path) {
    use reel_workflow::{Mode, Provenance, ReturnedResult, handoff::Journal};
    use std::collections::BTreeMap;
    sample::tone(&root.join("audition.wav"), 2, 220.0);
    let mut journal = Journal::open(&root.join("cue-journal")).unwrap();
    let ticket = journal.ticket();
    let result = ReturnedResult {
        schema: reel_workflow::RESULT_SCHEMA.into(),
        task_id: ticket.packet.task.id.clone(),
        task_key: ticket.packet.task_key.clone(),
        attempt_id: ticket.attempt_id.clone(),
        artifacts: BTreeMap::from([(
            "voice.wav".into(),
            sample::asset(
                &root.join("audition.wav"),
                "recording/cue/es/candidate",
                "audio/wav",
            ),
        )]),
        provenance: Provenance {
            mode: Mode::Direct,
            provider: Some("synthetic".into()),
            model: Some("fixture-v1".into()),
            executable: None,
        },
        worker_receipt: None,
    };
    assert_eq!(
        journal
            .import(result, &mut sample::Synthetic { pending: true })
            .unwrap_err()
            .code,
        "synthetic-pending"
    );
}
