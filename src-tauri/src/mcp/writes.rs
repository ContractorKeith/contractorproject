use serde_json::Value;

use crate::application::{ApplicationService, CommandActor, CommandContext};
use crate::error::ApplicationError;

use super::{arguments, to_json};

macro_rules! service_writes {
    ($($method:ident),* $(,)?) => {
        $(
            pub fn $method(
                service: &ApplicationService,
                context: CommandContext,
                args: Value,
            ) -> Result<Value, ApplicationError> {
                arguments(args).and_then(|request| to_json(service.$method(context, request)))
            }
        )*
    };
}

service_writes!(
    create_job,
    archive_job,
    restore_job,
    create_task,
    update_task,
    reorder_task,
    add_dependency,
    remove_dependency,
    update_schedule,
    update_task_duration,
    update_task_constraint,
    update_job_data_date,
    add_calendar_exception,
    remove_calendar_exception,
    update_task_progress,
    create_baseline,
    set_baseline_comparison_default,
);

pub fn command_context(
    client_name: &str,
    args: &Value,
) -> Result<CommandContext, ApplicationError> {
    let command_id =
        args.get("commandId")
            .and_then(Value::as_str)
            .ok_or(ApplicationError::InvalidInput {
                field: "commandId",
                message: "every write needs a commandId string".into(),
            })?;
    Ok(CommandContext {
        command_id: command_id.to_string(),
        actor: CommandActor::Agent,
        client_name: client_name.to_string(),
    })
}
