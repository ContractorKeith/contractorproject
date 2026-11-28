export const GANTT_READ_MODEL_VERSION = 7 as const;

export type GanttTaskKind = "summary" | "task" | "milestone";

export type GanttCalendarWeekday =
  | "monday"
  | "tuesday"
  | "wednesday"
  | "thursday"
  | "friday"
  | "saturday"
  | "sunday";

export interface GanttCalendar {
  workingWeekdays: GanttCalendarWeekday[];
  exceptionDates: string[];
}

export type GanttDependencyType = "FS" | "SS" | "FF" | "SF";

export interface GanttPredecessorLink {
  taskId: string;
  dependencyType: GanttDependencyType;
  lagMinutes: number;
}

export type GanttProgressStatus = "completed" | "inProgress" | "notStarted";

export interface GanttBaselineComparison {
  start: string;
  finish: string;
  durationMinutes: number;
  startVarianceMinutes: number;
  finishVarianceMinutes: number;
  durationVarianceMinutes: number;
}

export type GanttScheduleDriver =
  | { kind: "scheduleStart" }
  | { kind: "startConstraint"; date: string; normalizedDate: string }
  | { kind: "dataDate"; date: string }
  | {
      kind: "predecessor";
      taskId: string;
      dependencyType: GanttDependencyType;
      lagMinutes: number;
    };

export interface GanttCalendarGap {
  fromDate: string;
  toDate: string;
  nonWorkingDayCount: number;
}

export type GanttLateFinishLimit =
  | { kind: "deadline"; date: string; normalizedDate: string }
  | {
      kind: "successor";
      taskId: string;
      dependencyType: GanttDependencyType;
      lagMinutes: number;
    }
  | { kind: "projectFinish" };

export type GanttTaskExplanation =
  | { kind: "summary"; taskId: string }
  | { kind: "complete"; taskId: string; actualStart: string; actualFinish: string }
  | {
      kind: "scheduled";
      taskId: string;
      primaryDriver: GanttScheduleDriver;
      otherBindingDrivers: GanttScheduleDriver[];
      startedActualStart: string | null;
      calendarGap: GanttCalendarGap | null;
      totalFloatMinutes: number;
      critical: boolean;
      lateFinishLimit: GanttLateFinishLimit;
    };

export interface GanttRow {
  taskId: string;
  parentTaskId: string | null;
  logicalIndex: number;
  depth: number;
  positionInSet: number;
  setSize: number;
  sortKey: number;
  wbs: string;
  name: string;
  kind: GanttTaskKind;
  hasChildren: boolean;
  durationMinutes: number;
  start: string;
  finish: string;
  totalFloatMinutes: number;
  startNoEarlierThan: string | null;
  finishNoLaterThan: string | null;
  constraintViolated: boolean;
  critical: boolean;
  milestone: boolean;
  summary: boolean;
  percentComplete: number;
  actualStart: string | null;
  actualFinish: string | null;
  progressStatus: GanttProgressStatus;
  predecessors: GanttPredecessorLink[];
  baseline: GanttBaselineComparison | null;
  explanation: GanttTaskExplanation;
}

export interface GanttReadModel {
  contractVersion: typeof GANTT_READ_MODEL_VERSION;
  jobId: string;
  jobVersion: number;
  scheduleStart: string;
  scheduleFinish: string;
  dataDate: string | null;
  baselineId: string | null;
  rowCount: number;
  criticalTaskIds: string[];
  criticalPath: string[];
  calendar: GanttCalendar;
  rows: GanttRow[];
}

export class UnsupportedGanttReadModelError extends Error {
  readonly code = "unsupported_read_model_version";

  constructor(readonly receivedVersion: unknown) {
    super(`This schedule uses read model v${String(receivedVersion)}; this app reads v${GANTT_READ_MODEL_VERSION}. Rebuild so the app and its schedule core match.`);
    this.name = "UnsupportedGanttReadModelError";
  }
}

export function acceptGanttReadModel(payload: unknown): GanttReadModel {
  const receivedVersion =
    payload && typeof payload === "object" && "contractVersion" in payload ? payload.contractVersion : undefined;
  if (receivedVersion !== GANTT_READ_MODEL_VERSION) throw new UnsupportedGanttReadModelError(receivedVersion);
  return payload as GanttReadModel;
}
