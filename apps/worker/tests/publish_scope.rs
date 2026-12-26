//! Only a confirmed publication of this exact guild plan may trigger invalidation.

use std::cell::Cell;

use tjarvis_db::runtime_config::{
    PublishPlan, PublishResult, RuntimeConfigInputError, RuntimeConfigInputRepository,
    RuntimeConfigInputs, RuntimeConfigPublishError, RuntimeConfigPublishRepository,
};
use tjarvis_worker::runtime_config_compiler::{
    RuntimeConfigCompilerService, RuntimeConfigWorkerError,
};

const GUILD: &str = "tenant-alpha";
const FOREIGN: &str = "tenant-beta";
const OTHER_ID: &str = "foreign-config-id";

struct Inputs;

impl RuntimeConfigInputRepository for Inputs {
    fn load_inputs(&self, guild_id: &str) -> Result<RuntimeConfigInputs, RuntimeConfigInputError> {
        Ok(RuntimeConfigInputs {
            guild_id: guild_id.into(),
            guild_modules: vec![],
            module_settings: vec![],
            entitlements: vec![],
            current_runtime_config_version: None,
        })
    }
}

type Reply = Result<PublishResult, RuntimeConfigPublishError>;

struct Publisher<'a> {
    reply: &'a Cell<Option<Reply>>,
    markers: &'a Cell<usize>,
}

impl RuntimeConfigPublishRepository for Publisher<'_> {
    fn publish(&self, plan: &PublishPlan) -> Reply {
        assert_eq!(plan.guild_id, GUILD);
        assert_eq!(plan.version, 1);
        assert_eq!(self.markers.get(), 0, "invalidation preceded publication");
        self.reply.take().expect("duplicate publication")
    }

    fn publish_invalidation_marker(&self) {
        self.markers.set(self.markers.get() + 1);
    }
}

fn attempt(
    reply_for: impl FnOnce(&PublishPlan) -> Reply,
    expected_markers: usize,
) -> Result<PublishResult, RuntimeConfigWorkerError> {
    let reply = Cell::new(None);
    let markers = Cell::new(0);
    let service = RuntimeConfigCompilerService::new(
        Inputs,
        Publisher {
            reply: &reply,
            markers: &markers,
        },
    );
    let plan = service.plan(GUILD).unwrap();
    reply.set(Some(reply_for(&plan)));
    let result = service.compile_and_publish(GUILD);
    assert!(reply.take().is_none(), "publisher never called");
    assert_eq!(markers.get(), expected_markers);
    result
}

fn receipt(plan: &PublishPlan, published: bool) -> PublishResult {
    PublishResult {
        guild_id: plan.guild_id.clone(),
        runtime_config_id: plan.runtime_config_id.clone(),
        version: plan.version,
        published,
    }
}

#[test]
fn only_confirmed_matching_receipts_invalidate_once() {
    for published in [true, false] {
        let mut expected = None;
        let actual = attempt(
            |plan| {
                let result = receipt(plan, published);
                expected = Some(result.clone());
                Ok(result)
            },
            usize::from(published),
        )
        .unwrap();
        assert_eq!(Some(actual), expected);
    }
}

#[test]
fn mismatched_receipts_are_rejected_without_disclosure_or_invalidation() {
    let changes: [fn(&mut PublishResult); 3] = [
        // A different tenant may return the same version and config ID.
        |result| result.guild_id = FOREIGN.into(),
        |result| result.runtime_config_id = OTHER_ID.into(),
        |result| result.version = 90210,
    ];
    let mut reason = None;
    for published in [true, false] {
        for change in changes {
            let error = attempt(
                |plan| {
                    let mut result = receipt(plan, published);
                    change(&mut result);
                    Ok(result)
                },
                0,
            )
            .unwrap_err();
            let RuntimeConfigWorkerError::Publish(RuntimeConfigPublishError::Internal(message)) =
                error
            else {
                panic!("wrong error type: {error:?}");
            };
            assert!(!message.trim().is_empty());
            for marker in [GUILD, FOREIGN, OTHER_ID, "90210"] {
                assert!(!message.contains(marker));
            }
            assert_eq!(reason.get_or_insert_with(|| message.clone()), &message);
        }
    }
}

#[test]
fn publisher_errors_propagate_without_invalidation() {
    use RuntimeConfigPublishError::{Internal, NoChange, ValidationError};
    let failure = |error| attempt(|_| Err(error), 0).unwrap_err();
    assert!(matches!(
        failure(NoChange),
        RuntimeConfigWorkerError::Publish(NoChange)
    ));
    assert!(matches!(
        failure(ValidationError("invalid".into())),
        RuntimeConfigWorkerError::Publish(ValidationError(reason)) if reason == "invalid"
    ));
    assert!(matches!(
        failure(Internal("offline".into())),
        RuntimeConfigWorkerError::Publish(Internal(reason)) if reason == "offline"
    ));
}
