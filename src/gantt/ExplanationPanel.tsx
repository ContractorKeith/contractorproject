import type {
  GanttDependencyType,
  GanttLateFinishLimit,
  GanttRow,
  GanttScheduleDriver,
  GanttTaskExplanation,
} from "../types/gantt";
import { formatInstant, formatSignedDays } from "./format";
import "./explanationPanel.css";

export interface ExplanationPanelProps {
  row: GanttRow | null;
  taskNames?: ReadonlyMap<string, string>;
  workdayDurationMinutes?: number;
}

export function ExplanationPanel({ row, taskNames, workdayDurationMinutes = 480 }: ExplanationPanelProps) {
  const label = row ? `Schedule explanation for ${row.name}` : "Schedule explanation";
  return (
    <section className="explanation-panel" role="region" aria-label={label}>
      <h2 className="explanation-panel__title">
        <span className="explanation-panel__title-label">Schedule explanation</span>
        {row ? (
          <span className="explanation-panel__title-task">
            {row.name}{taskNames ? "" : ` · ${row.taskId}`}
          </span>
        ) : null}
      </h2>
      <div className="explanation-panel__facts">
        {row ? (
          explanationFactLines(row.explanation, taskNames, workdayDurationMinutes).map((line, index) => (
            <p className="explanation-panel__fact" key={index}>
              {line}
            </p>
          ))
        ) : (
          <p className="explanation-panel__fact explanation-panel__fact--empty">
            Focus a task to see what drives it.
          </p>
        )}
      </div>
    </section>
  );
}

function explanationFactLines(explanation: GanttTaskExplanation, names: ReadonlyMap<string, string> | undefined, workdayDurationMinutes: number): string[] {
  switch (explanation.kind) {
    case "summary":
      return ["Derived from children"];
    case "complete":
      return [
        `Complete · actual ${formatInstant(explanation.actualStart)} – ${formatInstant(
          explanation.actualFinish,
        )}`,
      ];
    case "scheduled": {
      const lines = [`Driver ${driverText(explanation.primaryDriver, names, workdayDurationMinutes)}`];
      for (const driver of explanation.otherBindingDrivers) {
        lines.push(`Also ${driverText(driver, names, workdayDurationMinutes)}`);
      }
      if (explanation.startedActualStart) {
        lines.push(`Started ${formatInstant(explanation.startedActualStart)}`);
      }
      if (explanation.calendarGap) {
        const { nonWorkingDayCount, fromDate, toDate } = explanation.calendarGap;
        const noun = nonWorkingDayCount === 1 ? "non-working day" : "non-working days";
        lines.push(`${nonWorkingDayCount} ${noun} between ${fromDate} and ${toDate}`);
      }
      lines.push(floatText(explanation.totalFloatMinutes, explanation.critical, workdayDurationMinutes));
      lines.push(limitText(explanation.lateFinishLimit, names, workdayDurationMinutes));
      return lines;
    }
  }
}

function driverText(driver: GanttScheduleDriver, names: ReadonlyMap<string, string> | undefined, workdayDurationMinutes: number): string {
  switch (driver.kind) {
    case "scheduleStart":
      return "Starts at schedule start";
    case "startConstraint":
      return `Start no earlier than ${driver.date}${appliedFragment(
        driver.date,
        driver.normalizedDate,
      )}`;
    case "dataDate":
      return `Pushed to data date ${formatInstant(driver.date)}`;
    case "predecessor":
      return `${finishAnchored(driver.dependencyType) ? "Finish after" : "After"} ${linkText(
        names?.get(driver.taskId) ?? driver.taskId,
        driver.dependencyType,
        driver.lagMinutes,
        workdayDurationMinutes,
      )}`;
  }
}

function floatText(totalFloatMinutes: number, critical: boolean, workdayDurationMinutes: number): string {
  const base = `Float ${formatSignedDays(totalFloatMinutes, workdayDurationMinutes)}`;
  return critical ? `${base} · critical` : base;
}

function limitText(limit: GanttLateFinishLimit, names: ReadonlyMap<string, string> | undefined, workdayDurationMinutes: number): string {
  switch (limit.kind) {
    case "deadline":
      return `Finish limited by deadline ${limit.date}${appliedFragment(
        limit.date,
        limit.normalizedDate,
      )}`;
    case "successor":
      return `Finish limited by successor ${linkText(
        names?.get(limit.taskId) ?? limit.taskId,
        limit.dependencyType,
        limit.lagMinutes,
        workdayDurationMinutes,
      )}`;
    case "projectFinish":
      return "Finish limited by project finish";
  }
}

function appliedFragment(date: string, normalizedDate: string): string {
  return normalizedDate !== date ? ` · applied ${normalizedDate}` : "";
}

function finishAnchored(type: GanttDependencyType): boolean {
  return type === "FF" || type === "SF";
}

function linkText(taskId: string, type: GanttDependencyType, lagMinutes: number, workdayDurationMinutes: number): string {
  if (lagMinutes === 0) return `${taskId} ${type}`;
  return `${taskId} ${type} ${formatSignedDays(lagMinutes, workdayDurationMinutes)}`;
}
