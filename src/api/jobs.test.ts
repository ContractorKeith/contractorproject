import { beforeEach, describe, expect, it, vi } from "vitest";

import { createGanttVerificationReadModel } from "../gantt/verificationFixture";
import { GANTT_READ_MODEL_VERSION } from "../types/gantt";

const invoke = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({ invoke }));

const { tauriJobClient } = await import("./jobs");

describe("tauriJobClient.getSchedule", () => {
  beforeEach(() => invoke.mockReset());

  it("returns a read model of the version this app reads", async () => {
    const readModel = createGanttVerificationReadModel();
    invoke.mockResolvedValue(readModel);

    await expect(tauriJobClient.getSchedule!("job")).resolves.toBe(readModel);
    expect(invoke).toHaveBeenCalledWith("get_schedule", { jobId: "job" });
  });

  it("rejects a pre-v6 payload without calendar facts instead of rendering it", async () => {
    const { calendar: _calendar, ...current } = createGanttVerificationReadModel();
    invoke.mockResolvedValue({ ...current, contractVersion: 5 });

    await expect(tauriJobClient.getSchedule!("job")).rejects.toMatchObject({
      code: "unsupported_read_model_version",
      receivedVersion: 5,
      message: expect.stringContaining(`reads v${GANTT_READ_MODEL_VERSION}`),
    });
  });

  it("rejects a payload with no contract version", async () => {
    invoke.mockResolvedValue({ rows: [] });

    await expect(tauriJobClient.getSchedule!("job")).rejects.toMatchObject({
      code: "unsupported_read_model_version",
      receivedVersion: undefined,
    });
  });
});
