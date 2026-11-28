use contractorproject_lib::application::{
    ApplicationError, ApplicationService, CalendarExceptionRequest, CommandActor, CommandContext,
    CreateBaselineRequest, CreateJobRequest, CreateTaskRequest, ExpectedScheduleInputs, Job,
    SetBaselineComparisonDefaultRequest, UpdateJobDataDateRequest, UpdateScheduleRequest,
    UpdateTaskDurationRequest,
};
use contractorproject_lib::scheduling::{CalendarWeekday, WorkingCalendar};
use rusqlite::Connection;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_COMMAND_ID: AtomicU64 = AtomicU64::new(1);

fn command_context() -> CommandContext {
    CommandContext {
        command_id: format!(
            "schedule-input-command-{}",
            NEXT_COMMAND_ID.fetch_add(1, Ordering::Relaxed)
        ),
        actor: CommandActor::User,
        client_name: "schedule-input-test".into(),
    }
}

fn weekday_calendar() -> WorkingCalendar {
    WorkingCalendar {
        working_weekdays: vec![
            CalendarWeekday::Monday,
            CalendarWeekday::Tuesday,
            CalendarWeekday::Wednesday,
            CalendarWeekday::Thursday,
            CalendarWeekday::Friday,
        ],
        workday_start_minute: 480,
        workday_duration_minutes: 480,
        exceptions: Vec::new(),
    }
}

fn seed_scheduled_job(path: &std::path::Path) -> (ApplicationService, Job) {
    let service = ApplicationService::open(path).expect("open service");
    let job = service
        .create_job(
            command_context(),
            CreateJobRequest {
                name: "Schedule input job".into(),
                timezone: "UTC".into(),
            },
        )
        .expect("job");
    let job = service
        .update_schedule(
            command_context(),
            UpdateScheduleRequest {
                job_id: job.id.clone(),
                schedule_start: Some("2026-08-17".into()),
                calendar: weekday_calendar(),
                expected_job_version: job.version,
                expected_schedule_inputs: None,
            },
        )
        .expect("schedule");
    let task = service
        .create_task(
            command_context(),
            CreateTaskRequest {
                job_id: job.id.clone(),
                parent_task_id: None,
                name: "Excavate".into(),
                expected_job_version: job.version,
            },
        )
        .expect("task");
    service
        .update_task_duration(
            command_context(),
            UpdateTaskDurationRequest {
                task_id: task.task.id.clone(),
                duration_minutes: Some(480),
                expected_version: task.task.version,
                expected_job_version: task.job_version,
            },
        )
        .expect("duration");
    let job = current_job(&service, &job.id);
    (service, job)
}

fn current_job(service: &ApplicationService, job_id: &str) -> Job {
    service
        .list_jobs()
        .expect("list jobs")
        .into_iter()
        .find(|job| job.id == job_id)
        .expect("job listed")
}

fn draft_basis(job: &Job) -> ExpectedScheduleInputs {
    ExpectedScheduleInputs {
        schedule_start: job.schedule_start.clone(),
        calendar: job.calendar.clone(),
    }
}

fn command_log(path: &std::path::Path) -> (i64, String) {
    let connection = Connection::open(path).expect("open audit database");
    let count = connection
        .query_row("SELECT COUNT(*) FROM command_log", [], |row| row.get(0))
        .expect("count command log");
    let summary = connection
        .query_row(
            "SELECT summary FROM command_log ORDER BY rowid DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .expect("latest summary");
    (count, summary)
}

fn create_and_switch_baselines(service: &ApplicationService, job_id: &str) {
    let version = current_job(service, job_id).version;
    service
        .create_baseline(
            command_context(),
            CreateBaselineRequest {
                job_id: job_id.into(),
                name: "Original plan".into(),
                expected_job_version: version,
            },
        )
        .expect("first baseline");
    let second = service
        .create_baseline(
            command_context(),
            CreateBaselineRequest {
                job_id: job_id.into(),
                name: "Revised plan".into(),
                expected_job_version: version + 1,
            },
        )
        .expect("second baseline");
    service
        .set_baseline_comparison_default(
            command_context(),
            SetBaselineComparisonDefaultRequest {
                job_id: job_id.into(),
                baseline_id: second.id,
                expected_job_version: version + 2,
            },
        )
        .expect("switch baseline");
}

fn conflicting_inputs(error: ApplicationError) -> Vec<&'static str> {
    assert_eq!(error.kind(), "version_conflict");
    match error {
        ApplicationError::InputsConflict {
            resource, inputs, ..
        } => {
            assert_eq!(resource, "job");
            inputs
        }
        other => panic!("expected an inputs conflict, got {other:?}"),
    }
}

#[test]
fn baseline_create_and_switch_between_draft_and_save_do_not_block_a_schedule_save() {
    let temp = tempfile::tempdir().expect("temp");
    let path = temp.path().join("contractorproject.sqlite3");
    let (service, drafted) = seed_scheduled_job(&path);

    create_and_switch_baselines(&service, &drafted.id);
    let before_save = current_job(&service, &drafted.id);
    assert_eq!(before_save.version, drafted.version + 3);
    let (audit_before, _) = command_log(&path);

    let saved = service
        .update_schedule(
            command_context(),
            UpdateScheduleRequest {
                job_id: drafted.id.clone(),
                schedule_start: Some("2026-08-24".into()),
                calendar: weekday_calendar(),
                expected_job_version: drafted.version,
                expected_schedule_inputs: Some(draft_basis(&drafted)),
            },
        )
        .expect("save over unrelated baseline commands");

    assert_eq!(saved.schedule_start.as_deref(), Some("2026-08-24"));
    assert_eq!(saved.version, before_save.version + 1);
    assert_eq!(
        command_log(&path),
        (audit_before + 1, "updated schedule settings".into())
    );
}

#[test]
fn baseline_create_and_switch_between_draft_and_save_do_not_block_a_data_date_save() {
    let temp = tempfile::tempdir().expect("temp");
    let path = temp.path().join("contractorproject.sqlite3");
    let (service, drafted) = seed_scheduled_job(&path);

    create_and_switch_baselines(&service, &drafted.id);
    let before_save = current_job(&service, &drafted.id);
    let (audit_before, _) = command_log(&path);

    let saved = service
        .update_job_data_date(
            command_context(),
            UpdateJobDataDateRequest {
                job_id: drafted.id.clone(),
                data_date: Some("2026-08-18".into()),
                expected_job_version: drafted.version,
                expected_data_date: Some(drafted.data_date.clone()),
            },
        )
        .expect("save over unrelated baseline commands");

    assert_eq!(saved.data_date.as_deref(), Some("2026-08-18"));
    assert_eq!(saved.version, before_save.version + 1);
    assert_eq!(
        command_log(&path),
        (audit_before + 1, "updated job data date".into())
    );
}

#[test]
fn another_writer_changing_a_schedule_input_raises_a_conflict_naming_it() {
    let temp = tempfile::tempdir().expect("temp");
    let path = temp.path().join("contractorproject.sqlite3");
    let (service, drafted) = seed_scheduled_job(&path);

    service
        .update_schedule(
            command_context(),
            UpdateScheduleRequest {
                job_id: drafted.id.clone(),
                schedule_start: Some("2026-08-31".into()),
                calendar: weekday_calendar(),
                expected_job_version: drafted.version,
                expected_schedule_inputs: None,
            },
        )
        .expect("other writer");
    let after_other_writer = current_job(&service, &drafted.id);
    let (audit_before, _) = command_log(&path);

    let error = service
        .update_schedule(
            command_context(),
            UpdateScheduleRequest {
                job_id: drafted.id.clone(),
                schedule_start: Some("2026-08-24".into()),
                calendar: weekday_calendar(),
                expected_job_version: after_other_writer.version,
                expected_schedule_inputs: Some(draft_basis(&drafted)),
            },
        )
        .expect_err("stale schedule start rejected even at the current job version");

    assert_eq!(conflicting_inputs(error), vec!["scheduleStart"]);
    assert_eq!(current_job(&service, &drafted.id), after_other_writer);
    assert_eq!(command_log(&path).0, audit_before);
}

#[test]
fn another_writer_changing_the_weekly_calendar_raises_a_calendar_conflict() {
    let temp = tempfile::tempdir().expect("temp");
    let path = temp.path().join("contractorproject.sqlite3");
    let (service, drafted) = seed_scheduled_job(&path);
    let mut six_day_week = weekday_calendar();
    six_day_week
        .working_weekdays
        .push(CalendarWeekday::Saturday);

    service
        .update_schedule(
            command_context(),
            UpdateScheduleRequest {
                job_id: drafted.id.clone(),
                schedule_start: drafted.schedule_start.clone(),
                calendar: six_day_week,
                expected_job_version: drafted.version,
                expected_schedule_inputs: None,
            },
        )
        .expect("other writer");

    let error = service
        .update_schedule(
            command_context(),
            UpdateScheduleRequest {
                job_id: drafted.id.clone(),
                schedule_start: Some("2026-08-24".into()),
                calendar: weekday_calendar(),
                expected_job_version: drafted.version,
                expected_schedule_inputs: Some(draft_basis(&drafted)),
            },
        )
        .expect_err("stale calendar rejected");

    assert_eq!(conflicting_inputs(error), vec!["calendar"]);
}

#[test]
fn another_writer_changing_the_data_date_raises_a_data_date_conflict() {
    let temp = tempfile::tempdir().expect("temp");
    let path = temp.path().join("contractorproject.sqlite3");
    let (service, drafted) = seed_scheduled_job(&path);

    service
        .update_job_data_date(
            command_context(),
            UpdateJobDataDateRequest {
                job_id: drafted.id.clone(),
                data_date: Some("2026-08-19".into()),
                expected_job_version: drafted.version,
                expected_data_date: None,
            },
        )
        .expect("other writer");
    let after_other_writer = current_job(&service, &drafted.id);

    let error = service
        .update_job_data_date(
            command_context(),
            UpdateJobDataDateRequest {
                job_id: drafted.id.clone(),
                data_date: Some("2026-08-18".into()),
                expected_job_version: after_other_writer.version,
                expected_data_date: Some(None),
            },
        )
        .expect_err("stale data date rejected");

    assert_eq!(conflicting_inputs(error), vec!["dataDate"]);
    assert_eq!(current_job(&service, &drafted.id), after_other_writer);
}

#[test]
fn calendar_exceptions_and_weekday_order_are_not_schedule_input_changes() {
    let temp = tempfile::tempdir().expect("temp");
    let path = temp.path().join("contractorproject.sqlite3");
    let (service, drafted) = seed_scheduled_job(&path);

    service
        .add_calendar_exception(
            command_context(),
            CalendarExceptionRequest {
                job_id: drafted.id.clone(),
                date: "2026-08-20".into(),
                expected_job_version: drafted.version,
            },
        )
        .expect("exception");
    let mut reordered = draft_basis(&drafted);
    reordered.calendar.working_weekdays.reverse();
    reordered.calendar.exceptions.clear();

    service
        .update_schedule(
            command_context(),
            UpdateScheduleRequest {
                job_id: drafted.id.clone(),
                schedule_start: Some("2026-08-24".into()),
                calendar: weekday_calendar(),
                expected_job_version: drafted.version,
                expected_schedule_inputs: Some(reordered),
            },
        )
        .expect("exception add is not a weekly calendar change");
}

#[test]
fn without_expected_inputs_a_stale_job_version_still_conflicts() {
    let temp = tempfile::tempdir().expect("temp");
    let path = temp.path().join("contractorproject.sqlite3");
    let (service, drafted) = seed_scheduled_job(&path);
    create_and_switch_baselines(&service, &drafted.id);

    let schedule_error = service
        .update_schedule(
            command_context(),
            UpdateScheduleRequest {
                job_id: drafted.id.clone(),
                schedule_start: Some("2026-08-24".into()),
                calendar: weekday_calendar(),
                expected_job_version: drafted.version,
                expected_schedule_inputs: None,
            },
        )
        .expect_err("stale job version rejected");
    assert!(matches!(
        schedule_error,
        ApplicationError::VersionConflict {
            resource: "job",
            ..
        }
    ));

    let data_date_error = service
        .update_job_data_date(
            command_context(),
            UpdateJobDataDateRequest {
                job_id: drafted.id.clone(),
                data_date: Some("2026-08-18".into()),
                expected_job_version: drafted.version,
                expected_data_date: None,
            },
        )
        .expect_err("stale job version rejected");
    assert!(matches!(
        data_date_error,
        ApplicationError::VersionConflict {
            resource: "job",
            ..
        }
    ));
}

#[test]
fn expected_inputs_are_optional_on_the_wire_and_a_null_data_date_is_an_expectation() {
    let schedule: UpdateScheduleRequest = serde_json::from_value(serde_json::json!({
        "jobId": "job-1",
        "scheduleStart": null,
        "calendar": { "workingWeekdays": ["monday"], "workdayStartMinute": 480, "workdayDurationMinutes": 480 },
        "expectedJobVersion": 1
    }))
    .expect("legacy schedule request");
    assert_eq!(schedule.expected_schedule_inputs, None);

    let legacy: UpdateJobDataDateRequest = serde_json::from_value(serde_json::json!({
        "jobId": "job-1",
        "dataDate": null,
        "expectedJobVersion": 1
    }))
    .expect("legacy data date request");
    assert_eq!(legacy.expected_data_date, None);

    let expecting_unset: UpdateJobDataDateRequest = serde_json::from_value(serde_json::json!({
        "jobId": "job-1",
        "dataDate": "2026-08-18",
        "expectedJobVersion": 1,
        "expectedDataDate": null
    }))
    .expect("data date request expecting no prior value");
    assert_eq!(expecting_unset.expected_data_date, Some(None));
}

#[test]
fn expected_schedule_inputs_must_state_the_schedule_start_even_when_null() {
    let calendar = serde_json::json!({
        "workingWeekdays": ["monday"],
        "workdayStartMinute": 480,
        "workdayDurationMinutes": 480
    });
    let request = |expected: serde_json::Value| {
        serde_json::from_value::<UpdateScheduleRequest>(serde_json::json!({
            "jobId": "job-1",
            "scheduleStart": "2026-08-17",
            "calendar": calendar,
            "expectedJobVersion": 1,
            "expectedScheduleInputs": expected
        }))
    };

    let missing = request(serde_json::json!({ "calendar": calendar }));
    assert!(
        missing.is_err(),
        "a missing expected scheduleStart must not default to null"
    );

    let unset = request(serde_json::json!({ "scheduleStart": null, "calendar": calendar }))
        .expect("an explicit null schedule start is an expectation");
    assert_eq!(
        unset
            .expected_schedule_inputs
            .map(|inputs| inputs.schedule_start),
        Some(None)
    );
}
