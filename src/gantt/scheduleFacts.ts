import type { GanttReadModel, GanttRow } from "../types/gantt";

export interface ScheduleSummaryFacts {
  leafCount: number;
  completedLeafCount: number;
  criticalUnfinishedCount: number;
  attentionCount: number;
  nextUnfinished: GanttRow | null;
}

export function isAttentionTask(row: GanttRow): boolean {
  return !row.summary && row.progressStatus !== "completed" && (row.constraintViolated || row.totalFloatMinutes < 0);
}

export function scheduleSummaryFacts(readModel: GanttReadModel): ScheduleSummaryFacts {
  const leaves = readModel.rows.filter((row) => !row.summary);
  const unfinished = leaves.filter((row) => row.progressStatus !== "completed");
  return {
    leafCount: leaves.length,
    completedLeafCount: leaves.length - unfinished.length,
    criticalUnfinishedCount: unfinished.filter((row) => row.critical).length,
    attentionCount: unfinished.filter(isAttentionTask).length,
    nextUnfinished:
      unfinished.reduce<GanttRow | null>((next, row) => {
        if (!next || row.start < next.start || (row.start === next.start && row.logicalIndex < next.logicalIndex)) {
          return row;
        }
        return next;
      }, null),
  };
}
