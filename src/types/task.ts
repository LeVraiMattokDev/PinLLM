export interface ScheduledTask {
  id: string;
  title: string;
  prompt: string;
  provider: string;
  model: string;
  runAtMs: number;
  repeatMinutes?: number;
  enabled: boolean;
  lastRunMs?: number;
  lastResult?: string;
  lastError?: string;
}
